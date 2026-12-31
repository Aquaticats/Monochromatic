//! What:
//!     The [`Four`] implementation for AArch64's NEON register type `std::arch::aarch64::float32x4_t`,
//!     which holds four 32-bit floats side by side in one 128-bit register.
//!     NEON is part of the AArch64 baseline,
//!     so every AArch64 CPU has it
//!     and the decoder never asks whether these instructions are available.
//! Why:
//!     The 32-point cosine transform works on four time samples per register
//!     (`decode/synthesis/dct32.rs`),
//!     and the eight-lane type [`Two`](super::Two) is two of these registers.
//!     A worked example:
//!     the register holds `[1, 2, 3, 4]`;
//!     adding `[10, 20, 30, 40]` returns `[11, 22, 33, 44]` in one `vaddq_f32` instruction,
//!     and reversing turns it into `[4, 3, 2, 1]`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::aarch64 module; there is no Node module for CPU SIMD registers.
//! // A float32x4_t holds four Float32 lanes and each intrinsic maps to one NEON instruction.
//! ```

/// What:
///     `super::Four` is the parent `lanes` module's four-lane register trait implemented here.
/// Why:
///     The `impl Four for float32x4_t` block below must name the trait it implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Four } from '../lanes.ts';
/// ```
use super::Four;
/// What:
///     `std::arch::aarch64::*` imports the AArch64 NEON intrinsic functions and vector types:
///     `vld1q_f32` (load four floats),
///     `vst1q_f32` (store four floats),
///     `vdupq_n_f32` (broadcast one float),
///     `vaddq_f32`,
///     `vsubq_f32`,
///     `vmulq_f32`,
///     `vcgtq_f32` and `vbslq_f32` (compare and bit-select for max),
///     `vrev64q_f32` and `vextq_f32` (lane reversal),
///     `vzip1q_f32` and `vzip2q_f32` (interleave halves),
///     and `vcombine_f32` with `vget_low_f32` and `vget_high_f32` (join two half registers into one).
///     The glob brings every name into scope because each method uses a differently named instruction.
/// Why:
///     Every method's body is one or two of these calls;
///     importing them once at the top keeps each body to the instruction it issues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to Rust's std::arch::aarch64 module.
/// ```
use std::arch::aarch64::*;

/// What:
///     `impl Four for std::arch::aarch64::float32x4_t` gives the four-lane NEON register every operation
///     of the [`Four`] trait using AArch64 intrinsics.
///     The `#[cfg(target_arch = "aarch64")]` keeps the block and its NEON instructions out of other targets.
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` let each method paste into its caller,
///     and `unused_unsafe` keeps a build where an intrinsic is a safe call from warning about the
///     documentation-carrying `unsafe` blocks.
///     NEON is baseline on AArch64 (every AArch64 CPU has it),
///     the loads and stores are of whole `[f32; 4]` arrays at any alignment,
///     and the other operations only read registers.
/// Why:
///     This is the AArch64 register type made usable by the generic cosine transform and the
///     two-register eight-lane type without any run-time feature check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // float32x4_t implements Four using NEON intrinsics.
/// ```
#[cfg(target_arch = "aarch64")]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::aarch64::float32x4_t {
    /// What:
    ///     `load` reads four consecutive `f32` values from the borrowed array `from` into a
    ///     `float32x4_t` with the NEON load `vld1q_f32`;
    ///     `from.as_ptr()` takes a raw pointer to the first float.
    /// Why:
    ///     The decoder hands the transform four floats in an array;
    ///     one load fills all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Float32x4 { return load4Floats(from.dataPtr); }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        // What:     `unsafe { return vld1q_f32(from.as_ptr()) }` calls the NEON load inside an
        //           `unsafe` block because the compiler cannot prove the raw pointer spans four floats;
        //           `from.as_ptr()` returns a raw `*const f32`, and the explicit `return` returns it.
        // Why:      One 128-bit load copies the four lanes from the caller's array.
        // SAFETY:   NEON is baseline on AArch64 and `from` is a whole `[f32; 4]`, so the pointer points
        //           at four valid floats; `vld1q_f32` reads exactly those sixteen bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return load4Floats(from.dataPtr);
        // ```
        unsafe { return vld1q_f32(from.as_ptr()) }
    }
    /// What:
    ///     `store` writes the four lanes of `self` into the borrowed four-float array `to`
    ///     with the NEON store `vst1q_f32`;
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
        // What:     `unsafe { vst1q_f32(to.as_mut_ptr(), self) }` calls the NEON store with the
        //           destination pointer and the source register; it has no return value because
        //           `vst1q_f32` yields `()`.
        // Why:      One 128-bit store writes all four lanes to the array in lane order.
        // SAFETY:   NEON is baseline on AArch64 and `to` is a whole `[f32; 4]`, so the mutable pointer
        //           covers four writable floats; `vst1q_f32` writes exactly those sixteen bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store4Floats(to.dataPtr, this);
        // ```
        unsafe { vst1q_f32(to.as_mut_ptr(), self) }
    }
    /// What:
    ///     `all` builds a `float32x4_t` with `x` copied into all four lanes with `vdupq_n_f32`.
    /// Why:
    ///     The cosine transform multiplies every lane by a constant scale and starts window sums at zero;
    ///     one duplicate instruction supplies the value in all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Float32x4 { return splat4(x); }
    /// ```
    #[inline(always)]
    fn all(x: f32) -> Self {
        // What:     `unsafe { return vdupq_n_f32(x) }` calls the intrinsic that places `x` in every
        //           lane of a register and returns it explicitly.
        // Why:      A single register value replaces building a four-float array and loading it.
        // SAFETY:   NEON is baseline on AArch64; `vdupq_n_f32` only builds a register value and touches no memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return splat4(x);
        // ```
        unsafe { return vdupq_n_f32(x) }
    }
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o` with the NEON instruction `vaddq_f32`,
    ///     each of the four additions rounding independently to `f32`.
    /// Why:
    ///     The cosine transform adds four lanes per instruction in the same lane order as the scalar code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Float32x4): Float32x4 { return add4(this, o); }
    /// ```
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return vaddq_f32(self, o) }` passes both registers to the packed
        //           single-precision add and returns the result register.
        // Why:      One instruction adds all four lanes; each lane's rounding matches `Plain::add`.
        // SAFETY:   NEON is baseline on AArch64; `vaddq_f32` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return add4(this, o);
        // ```
        unsafe { return vaddq_f32(self, o) }
    }
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o` with `vsubq_f32`,
    ///     each subtraction rounding independently.
    /// Why:
    ///     The cosine transform's odd half subtracts reflected inputs four samples at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Float32x4): Float32x4 { return sub4(this, o); }
    /// ```
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return vsubq_f32(self, o) }` subtracts the second register's lanes
        //           from the first's and returns the packed result.
        // Why:      One instruction subtracts all four lanes with the scalar code's rounding.
        // SAFETY:   NEON is baseline on AArch64; `vsubq_f32` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sub4(this, o);
        // ```
        unsafe { return vsubq_f32(self, o) }
    }
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o` with `vmulq_f32`,
    ///     each product rounding independently.
    /// Why:
    ///     The transform and Layer I window multiply four samples by four weights per instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Float32x4): Float32x4 { return mul4(this, o); }
    /// ```
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return vmulq_f32(self, o) }` multiplies the two registers lane by lane
        //           and returns the packed product.
        // Why:      One instruction multiplies all four lanes with the scalar code's rounding.
        // SAFETY:   NEON is baseline on AArch64; `vmulq_f32` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mul4(this, o);
        // ```
        unsafe { return vmulq_f32(self, o) }
    }
    /// What:
    ///     `max` returns the lane-by-lane greater value by comparing `self > o` into a lane mask
    ///     and bit-selecting between the two registers,
    ///     choosing `o`'s lane when either side is NaN or the two are equal (including `+0.0` and `-0.0`);
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     NEON's own `vmaxq_f32` has different rules for NaN and equal zeros,
    ///     so compare-plus-select reproduces [`Plain`](super::Plain)'s test oracle exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Float32x4): Float32x4 {
    ///   const mask = gt4(this, o); // all-ones where this > o
    ///   return select(mask, this, o);
    /// }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // What:     `vcgtq_f32(self, o)` produces a mask register with all ones in a lane where
        //           `self` is greater and zero elsewhere; `vbslq_f32(mask, self, o)` selects `self`'s
        //           bit where the mask bit is one and `o`'s bit where it is zero, returning the new
        //           register explicitly.
        // Why:      A false comparison (including NaN and equal zeros) selects `o`, matching `Plain::max`.
        // SAFETY:   NEON is baseline on AArch64; these instructions only read their register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return select(gt4(this, o), this, o);
        // ```
        unsafe {
            // Not `vmaxq_f32`, which has its own rules for NaN and for two zeros.
            return vbslq_f32(vcgtq_f32(self, o), self, o);
        }
    }
    /// What:
    ///     `reversed` returns the four lanes in reverse order:
    ///     `vrev64q_f32` swaps the two floats inside each 64-bit pair and `vextq_f32::<2>` shifts
    ///     the pair halves by two lanes,
    ///     turning `[a, b, c, d]` into `[d, c, b, a]`.
    /// Why:
    ///     The eight-lane type reverses eight lanes by reversing each four-lane half and swapping the halves;
    ///     this is one half's reverse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Float32x4 {
    ///   const pairs = reverseWithinPairs(this); // [a,b,c,d] -> [b,a,d,c]
    ///   return extractStartingAtLane2(pairs, pairs); // [d,c,b,a]
    /// }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        // What:     `let pairs = vrev64q_f32(self);` swaps the two floats within each 64-bit pair,
        //           then `unsafe { return vextq_f32::<2>(pairs, pairs) }` concatenates `pairs` with itself
        //           and extracts two vectors' worth starting two floats in, returning the reversed lanes.
        // Why:      Two NEON shuffles reverse four lanes without memory moves.
        // SAFETY:   NEON is baseline on AArch64; both instructions only read register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pairs = vrev64q_f32(self);
        // return vextq_f32(pairs, pairs, 2);
        // ```
        // SAFETY: NEON is baseline on AArch64; `vrev64q_f32` and `vextq_f32` only read registers.
        unsafe {
            let pairs = vrev64q_f32(self);
            return vextq_f32::<2>(pairs, pairs);
        }
    }
    /// What:
    ///     `transpose` turns four input registers (rows) into four output registers (columns):
    ///     output row `j` holds lane `j` of every input row.
    ///     It interleaves the low halves and the high halves of rows 0/1 and rows 2/3 with
    ///     `vzip1q_f32` and `vzip2q_f32`,
    ///     then combines the low or high halves with `vcombine_f32`.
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
    /// transpose(x: Float32x4[]): Float32x4[] {
    ///   const [ab, ab2] = [zipLow(x[0], x[1]), zipHigh(x[0], x[1])];
    ///   const [cd, cd2] = [zipLow(x[2], x[3]), zipHigh(x[2], x[3])];
    ///   const low = (a, b) => combine(getLow(a), getLow(b));
    ///   const high = (a, b) => combine(getHigh(a), getHigh(b));
    ///   return [low(ab, cd), high(ab, cd), low(ab2, cd2), high(ab2, cd2)];
    /// }
    /// ```
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        // What:     `vzip1q_f32(a, b)` interleaves the low two lanes of two registers
        //           (`[a0, b0, a1, b1]`) and `vzip2q_f32(a, b)` interleaves the high two
        //           (`[a2, b2, a3, b3]`); the two `let` lines name those four intermediate registers.
        // Why:      Pairwise interleaving prepares each column's four lanes in two registers before combining halves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [ab, ab2] = [zipLow(x[0], x[1]), zipHigh(x[0], x[1])];
        // const [cd, cd2] = [zipLow(x[2], x[3]), zipHigh(x[2], x[3])];
        // ```
        // SAFETY: NEON is baseline on AArch64; `x` is a `[Self; 4]` array of registers and these instructions only read registers.
        unsafe {
            let (ab, ab2) = (vzip1q_f32(x[0], x[1]), vzip2q_f32(x[0], x[1]));
            let (cd, cd2) = (vzip1q_f32(x[2], x[3]), vzip2q_f32(x[2], x[3]));
            // NEON is baseline on AArch64, so this target needs no `#[target_feature]` on the
            // closures and they compile to the same inlined combines as named functions would.
            // What:     `low` is a closure taking two registers and returning a register made of
            //           their low halves; `high` does the same with their high halves.
            //           A closure is a function value that captures nothing here and is called twice each.
            // Why:      The closures stay the two named helpers `low` and `high` because NEON is
            //           baseline on AArch64, so each closure compiles to the same inlined instructions
            //           as a module-level named function; the `return` inside satisfies the explicit-return lint.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const low = (a, b) => combine(getLow(a), getLow(b));
            // const high = (a, b) => combine(getHigh(a), getHigh(b));
            // ```
            let low = |a, b| return vcombine_f32(vget_low_f32(a), vget_low_f32(b));
            let high = |a, b| return vcombine_f32(vget_high_f32(a), vget_high_f32(b));
            // What:     The returned array pairs the four columns: `low(ab, cd)` is column 0,
            //           `high(ab, cd)` column 1, `low(ab2, cd2)` column 2 and `high(ab2, cd2)` column 3;
            //           the explicit `return` hands the array to the caller.
            // Why:      Each output register now holds one column of the original four-by-four grid.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [low(ab, cd), high(ab, cd), low(ab2, cd2), high(ab2, cd2)];
            // ```
            return [low(ab, cd), high(ab, cd), low(ab2, cd2), high(ab2, cd2)];
        }
    }
}
