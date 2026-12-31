//! What:
//!     The [`Four`] implementation for WebAssembly's 128-bit SIMD register `std::arch::wasm32::v128`,
//!     which holds four 32-bit floats side by side.
//!     The `simd128` target feature is decided when the module is built,
//!     so a build with it enabled can use these instructions on every run and one without it compiles this file out.
//! Why:
//!     The 32-point cosine transform works on four time samples per register
//!     (`decode/synthesis/dct32.rs`),
//!     and the eight-lane type [`Two`](super::Two) is two of these registers.
//!     A worked example:
//!     the register holds `[1, 2, 3, 4]`;
//!     adding `[10, 20, 30, 40]` returns `[11, 22, 33, 44]` with one `f32x4_add` instruction,
//!     and reversing turns it into `[4, 3, 2, 1]`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::wasm32 module; WebAssembly SIMD has no Node module.
//! // A v128 holds four Float32 lanes and each intrinsic maps to one WebAssembly SIMD instruction.
//! ```

/// What:
///     `super::Four` is the parent `lanes` module's four-lane register trait implemented here.
/// Why:
///     The `impl Four for v128` block below must name the trait it implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Four } from '../lanes.ts';
/// ```
use super::Four;
/// What:
///     `std::arch::wasm32::*` imports the WebAssembly SIMD intrinsic functions and the `v128` type:
///     `v128_load` and `v128_store` (load and store four floats through a pointer),
///     `f32x4_splat` (broadcast one float),
///     `f32x4_add`,
///     `f32x4_sub`,
///     `f32x4_mul`,
///     `f32x4_gt` and `v128_bitselect` (compare and select for max),
///     `i32x4_shuffle` and `i64x2_shuffle` (lane shuffles for reverse and transpose),
///     and `i32x4_shuffle` twice more for reversing.
///     The glob brings every name into scope because each method uses a differently named instruction.
/// Why:
///     Every method's body is one or two of these calls;
///     importing them once at the top keeps each body to the instruction it issues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to Rust's std::arch::wasm32 module.
/// ```
use std::arch::wasm32::*;

/// What:
///     `impl Four for std::arch::wasm32::v128` gives the four-lane WebAssembly register every operation
///     of the [`Four`] trait using `simd128` intrinsics.
///     The `#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]` keeps the block
///     and its SIMD instructions out of wasm builds without the feature and out of other targets.
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` let each method paste into its caller,
///     and `unused_unsafe` keeps a build where an intrinsic is a safe call from warning about the
///     documentation-carrying `unsafe` blocks.
///     The feature is fixed at compile time,
///     the loads and stores are of whole `[f32; 4]` arrays through pointers cast to `*const v128` / `*mut v128`,
///     and the other operations only read registers.
/// Why:
///     This is the WebAssembly register type made usable by the generic cosine transform and the
///     two-register eight-lane type without any run-time feature check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // v128 implements Four using WebAssembly SIMD intrinsics.
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::wasm32::v128 {
    /// What:
    ///     `load` reads four consecutive `f32` values from the borrowed array `from` into a `v128` with `v128_load`;
    ///     `from.as_ptr()` is a raw `*const f32` and `.cast()` changes the pointer's type to
    ///     `*const v128` without changing the address.
    /// Why:
    ///     The decoder hands the transform four floats in an array;
    ///     one 128-bit load copies all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): v128 { return load4Floats(from.dataPtr); }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        // What:     `unsafe { return v128_load(from.as_ptr().cast()) }` calls the intrinsic inside an
        //           `unsafe` block because the compiler cannot prove the raw pointer spans four floats;
        //           `.cast()` reinterprets the pointer as pointing at a 128-bit vector, and `return` returns it.
        // Why:      One 128-bit load copies the four lanes from the caller's array.
        // SAFETY:   The `simd128` feature is on, and `from` is a whole `[f32; 4]`, so the pointer points
        //           at four valid floats; `v128_load` reads exactly sixteen bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return load4Floats(from.dataPtr);
        // ```
        unsafe { return v128_load(from.as_ptr().cast()) }
    }
    /// What:
    ///     `store` writes the four lanes of `self` into the borrowed four-float array `to` with `v128_store`;
    ///     `to.as_mut_ptr()` is a raw `*mut f32` and `.cast()` makes it a `*mut v128`.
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
        // What:     `unsafe { v128_store(to.as_mut_ptr().cast(), self) }` calls the store with the
        //           cast destination pointer and the source register; it has no return value because
        //           `v128_store` yields `()`.
        // Why:      One 128-bit store writes all four lanes to the array in lane order.
        // SAFETY:   The `simd128` feature is on and `to` is a whole `[f32; 4]`, so the mutable pointer
        //           covers four writable floats; `v128_store` writes exactly sixteen bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store4Floats(to.dataPtr, this);
        // ```
        unsafe { v128_store(to.as_mut_ptr().cast(), self) }
    }
    /// What:
    ///     `all` builds a `v128` with `x` copied into all four lanes with `f32x4_splat`.
    /// Why:
    ///     The cosine transform multiplies every lane by a constant scale and starts window sums at zero;
    ///     one splat instruction supplies the value in all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): v128 { return splat4(x); }
    /// ```
    #[inline(always)]
    fn all(x: f32) -> Self {
        // What:     `unsafe { return f32x4_splat(x) }` calls the intrinsic that places `x` in every
        //           lane of a register and returns it explicitly.
        // Why:      A single register value replaces building a four-float array and loading it.
        // SAFETY:   The `simd128` feature is on; `f32x4_splat` only builds a register value and touches no memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return splat4(x);
        // ```
        unsafe { return f32x4_splat(x) }
    }
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o` with the WebAssembly SIMD instruction `f32x4_add`,
    ///     each of the four additions rounding independently to `f32`.
    /// Why:
    ///     The cosine transform adds four lanes per instruction in the same lane order as the scalar code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: v128): v128 { return add4(this, o); }
    /// ```
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return f32x4_add(self, o) }` passes both registers to the packed add
        //           and returns the result register.
        // Why:      One instruction adds all four lanes; each lane's rounding matches `Plain::add`.
        // SAFETY:   The `simd128` feature is on; `f32x4_add` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return add4(this, o);
        // ```
        unsafe { return f32x4_add(self, o) }
    }
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o` with `f32x4_sub`,
    ///     each subtraction rounding independently.
    /// Why:
    ///     The cosine transform's odd half subtracts reflected inputs four samples at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: v128): v128 { return sub4(this, o); }
    /// ```
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return f32x4_sub(self, o) }` subtracts the second register's lanes
        //           from the first's and returns the packed result.
        // Why:      One instruction subtracts all four lanes with the scalar code's rounding.
        // SAFETY:   The `simd128` feature is on; `f32x4_sub` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sub4(this, o);
        // ```
        unsafe { return f32x4_sub(self, o) }
    }
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o` with `f32x4_mul`,
    ///     each product rounding independently.
    /// Why:
    ///     The transform and Layer I window multiply four samples by four weights per instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: v128): v128 { return mul4(this, o); }
    /// ```
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return f32x4_mul(self, o) }` multiplies the two registers lane by lane
        //           and returns the packed product.
        // Why:      One instruction multiplies all four lanes with the scalar code's rounding.
        // SAFETY:   The `simd128` feature is on; `f32x4_mul` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mul4(this, o);
        // ```
        unsafe { return f32x4_mul(self, o) }
    }
    /// What:
    ///     `max` returns the lane-by-lane greater value by comparing `self > o` into a lane mask
    ///     with `f32x4_gt` and bit-selecting between the two registers with `v128_bitselect`,
    ///     choosing `o`'s lane when either side is NaN or the two are equal (including `+0.0` and `-0.0`);
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     WebAssembly's own `f32x4_max` has different rules for NaN and equal zeros,
    ///     so compare-plus-select reproduces [`Plain`](super::Plain)'s test oracle exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: v128): v128 {
    ///   const mask = gt4(this, o); // all-ones where this > o
    ///   return bitselect(this, o, mask);
    /// }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // What:     `f32x4_gt(self, o)` produces an all-ones mask where `self` is greater and zero
        //           elsewhere; `v128_bitselect(self, o, mask)` returns `self`'s bits where the mask bit
        //           is one and `o`'s bits where it is zero, and the explicit `return` returns it.
        // Why:      A false comparison (including NaN and equal zeros) selects `o`, matching `Plain::max`.
        // SAFETY:   The `simd128` feature is on; these instructions only read their register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bitselect(this, o, gt4(this, o));
        // ```
        unsafe {
            // Not `f32x4_max`, which has its own rules for NaN and for two zeros.
            return v128_bitselect(self, o, f32x4_gt(self, o));
        }
    }
    /// What:
    ///     `reversed` returns the four lanes in reverse order using `i32x4_shuffle::<3, 2, 1, 0>(self, self)`,
    ///     whose four compile-time lane indices pick lanes 3,
    ///     2,
    ///     1,
    ///     0 in order.
    /// Why:
    ///     The eight-lane type reverses eight lanes by reversing each four-lane half and swapping the halves;
    ///     this is one half's reverse in one instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): v128 { return shuffle4(this, this, [3, 2, 1, 0]); }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        // What:     `unsafe { return i32x4_shuffle::<3, 2, 1, 0>(self, self) }` passes `self` twice
        //           and four compile-time lane selectors; the result is `[lane 3, lane 2, lane 1, lane 0]`.
        // Why:      One shuffle produces the reversed four lanes without memory moves.
        // SAFETY:   The `simd128` feature is on; `i32x4_shuffle` only reads register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return shuffle4(this, this, [3, 2, 1, 0]);
        // ```
        unsafe { return i32x4_shuffle::<3, 2, 1, 0>(self, self) }
    }
    /// What:
    ///     `transpose` turns four input registers (rows) into four output registers (columns):
    ///     output row `j` holds lane `j` of every input row.
    ///     It interleaves rows 0/1 and rows 2/3 into pairs of registers with `i32x4_shuffle`
    ///     (`<0, 4, 1, 5>` takes lanes 0 and 1 of each,
    ///     `<2, 6, 3, 7>` takes lanes 2 and 3 of each),
    ///     then joins those pairs as 64-bit lane pairs with `i64x2_shuffle`.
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
    /// transpose(x: v128[]): v128[] {
    ///   const [ab, ab2] = [shuffle4(x[0], x[1], [0, 4, 1, 5]), shuffle4(x[0], x[1], [2, 6, 3, 7])];
    ///   const [cd, cd2] = [shuffle4(x[2], x[3], [0, 4, 1, 5]), shuffle4(x[2], x[3], [2, 6, 3, 7])];
    ///   return [shuffle2(ab, cd, [0, 2]), shuffle2(ab, cd, [1, 3]),
    ///           shuffle2(ab2, cd2, [0, 2]), shuffle2(ab2, cd2, [1, 3])];
    /// }
    /// ```
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        // What:     `i32x4_shuffle::<0, 4, 1, 5>(x[0], x[1])` takes lane 0 and 1 of `x[0]` and
        //           lane 0 and 1 of `x[1]` (indices 0 to 3 name lanes of the first argument, 4 to 7
        //           name lanes of the second), giving `[a, e, b, f]`;
        //           `<2, 6, 3, 7>` takes the high two lanes giving `[c, g, d, h]`.
        //           The `let (..)` lines name the four interleaved registers for rows 0/1 and 2/3.
        // Why:      Each 64-bit pair now holds one lane position from two rows, ready to pair with rows 2/3.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [ab, ab2] = [shuffle4(x[0], x[1], [0, 4, 1, 5]), shuffle4(x[0], x[1], [2, 6, 3, 7])];
        // const [cd, cd2] = [shuffle4(x[2], x[3], [0, 4, 1, 5]), shuffle4(x[2], x[3], [2, 6, 3, 7])];
        // ```
        // SAFETY: The `simd128` feature is on; `x` is a `[Self; 4]` array of registers and these shuffles only read registers.
        unsafe {
            let (ab, ab2) = (
                i32x4_shuffle::<0, 4, 1, 5>(x[0], x[1]),
                i32x4_shuffle::<2, 6, 3, 7>(x[0], x[1]),
            );
            let (cd, cd2) = (
                i32x4_shuffle::<0, 4, 1, 5>(x[2], x[3]),
                i32x4_shuffle::<2, 6, 3, 7>(x[2], x[3]),
            );
            // What:     `i64x2_shuffle::<0, 2>(ab, cd)` treats each `v128` as two 64-bit lanes and
            //           picks lane 0 of `ab` and lane 0 of `cd` (index 2 is `cd`'s first 64-bit lane),
            //           giving `[a, e, i, m]`; `<1, 3>` picks the second 64-bit lanes giving `[b, f, j, n]`.
            //           The same two shuffles on `ab2` and `cd2` give `[c, g, k, o]` and `[d, h, l, p]`.
            // Why:      Joining 64-bit lane pairs produces the four columns in the returned array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [shuffle2(ab, cd, [0, 2]), shuffle2(ab, cd, [1, 3]),
            //         shuffle2(ab2, cd2, [0, 2]), shuffle2(ab2, cd2, [1, 3])];
            // ```
            return [
                i64x2_shuffle::<0, 2>(ab, cd),
                i64x2_shuffle::<1, 3>(ab, cd),
                i64x2_shuffle::<0, 2>(ab2, cd2),
                i64x2_shuffle::<1, 3>(ab2, cd2),
            ];
        }
    }
}
