//! What:
//!     The check whether one subband's 18 frequency lines are all zero,
//!     scalar on most targets and four lanes at a time with wasm SIMD128.
//! Why:
//!     Encoders low-pass the top subbands to silence,
//!     so most granules carry many all-zero subbands in their upper range.
//!     The long IMDCT skips its 18 dot products for a subband whose lines are all zero and writes
//!     the exact zero pattern the transform would have produced instead.
//!     This file is the one place that decides whether that shortcut applies.
//!
//! What the sound gets:
//!     A silent subband contributes no sound;
//!     this function only proves there is no sound to calculate,
//!     so the listener hears the same samples at lower cost.
//!     Both positive and negative zero count as silent,
//!     because `0.0 * cosine` and `-0.0 * cosine` both produce values that add to positive zero;
//!     a NaN or infinity is not zero and causes the full transform to run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function silent(lines: Float32Array): boolean;
//! ```

/// What:
///     `use crate::frame::SUBBAND_LINES;` imports the constant 18 that says how many frequency
///     lines one subband holds.
///     Its siblings are `GRANULE_LINES` (576,
///     all subbands of a granule) and `SUBBANDS` (32);
///     `usize` is the type because array lengths and slice indices use it.
/// Why:
///     The check must visit exactly one subband's 18 lines,
///     and naming the constant keeps the wasm load offsets and the scalar loop bound tied to the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUBBAND_LINES = 18;
/// ```
use crate::frame::SUBBAND_LINES;

/// What:
///     `silent` returns true when every one of `l`'s 18 `f32` lines is either `+0.0` or `-0.0`,
///     and false for any other value,
///     including a denormal,
///     an infinity,
///     and a NaN.
///     Its sibling form for another length would take a slice instead of `&[f32; SUBBAND_LINES]`;
///     the fixed reference states the length in the type so the wasm version can load exact
///     4-lane groups without checking bounds,
///     and the scalar version can compare all 18 elements.
/// Why:
///     The long-block transform's **D21** shortcut may replace the dot products of a silent subband
///     with the exact signs the dot products would have produced,
///     but only when every line really is zero.
///     The scalar fallback uses `.iter().all(...)` so the first nonzero line stops the check;
///     the wasm version compares four groups of four lanes and the two leftover lines 16 and 17,
///     then combines the four comparisons with vertical ORs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function silent(l: Float32Array): boolean {
///   return l.every(x => x === 0);
/// }
/// ```
#[inline]
pub(super) fn silent(l: &[f32; SUBBAND_LINES]) -> bool {
    // What:
    //     The first block is compiled only on wasm32 when the `simd128` feature is enabled.
    //     It compares four 4-lane groups with `f32x4_ne(..., z)` where `z` is zero,
    //     ORs the four boolean-lane vectors together,
    //     and checks `!v128_any_true(any)` for lanes 0..16 plus the two scalar comparisons
    //     `l[16] == 0.0` and `l[17] == 0.0` for the final pair.
    //     The function returns that value directly with `return` because this block is the whole
    //     function on that target.
    // Why:
    //     Comparing 18 floats four at a time is fewer instructions than the scalar iterator on wasm,
    //     and the lane ORs combine the per-lane "not zero" flags into one true/false answer.
    //     The trailing two scalars cover indices 16 and 17,
    //     since four groups of four cover 0 through 15.
    //
    // SAFETY: the wasm loads at offsets 0, 4, 8 and 12 read 16 floats inside the 18-float array.
    // In TS you'd write (pseudocode):
    // ```ts
    // // On wasm with simd128:
    // const z = splat4(0);
    // const ne = (at: number) => ne4(load4(l, at), z);
    // const any = or4(or4(ne(0), ne(4)), or4(ne(8), ne(12)));
    // return !anyTrue(any) && l[16] === 0 && l[17] === 0;
    // ```
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        /// What:
        ///     `use std::arch::wasm32::*;` imports the wasm SIMD128 intrinsic functions and types,
        ///     such as `f32x4_splat`,
        ///     `f32x4_ne`,
        ///     `v128_or`,
        ///     `v128_any_true` and `v128_load`.
        ///     Its siblings are the x86-64 and AArch64 intrinsic modules and scalar comparison;
        ///     only wasm32 builds with `simd128` compile it.
        /// Why:
        ///     The four-lane comparison needs those intrinsics to run in `v128` registers.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Built in, using a wasm SIMD library that maps to these intrinsics.
        /// ```
        use std::arch::wasm32::*;
        // What:
        //     `let z = f32x4_splat(0.0);` broadcasts `0.0` into all four lanes of a `v128`.
        // Why:
        //     Every lane group is compared against this positive-zero vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = splat4(0);
        // ```
        let z = f32x4_splat(0.0);
        // What:
        //     `let ne = |at: usize| return f32x4_ne(unsafe { v128_load(l.as_ptr().add(at).cast()) }, z);`
        //     defines a closure named `ne` that takes an offset `at`,
        //     loads four `f32`s from the array starting at `at` as a `v128` (inside an `unsafe`
        //     block whose SAFETY comment names the offsets),
        //     and returns the lane-wise "not equal to zero" mask by comparing with `z`.
        //     The closure has an explicit `return` inside it so its result is plain.
        // Why:
        //     The same four-lane comparison is used at offsets 0, 4, 8 and 12;
        //     one named closure avoids repeating the load and compare four times.
        //     The sibling would be a full named function taking the slice and offset,
        //     which would need the slice passed at every use.
        //
        // SAFETY: four-float loads at 0, 4, 8 and 12 inside the 18.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ne = (at: number): Vec4 => ne4(load4(l, at), z);
        // ```
        let ne = |at: usize| return f32x4_ne(unsafe { v128_load(l.as_ptr().add(at).cast()) }, z);
        // What:
        //     `let any = v128_or(v128_or(ne(0), ne(4)), v128_or(ne(8), ne(12)));` ORs the four
        //     mask vectors into one mask vector whose lanes are true wherever any group had a
        //     nonzero value.
        //     `v128_or` is a bitwise OR over the 128-bit vector,
        //     and the nested calls combine all four comparisons into one value.
        // Why:
        //     `v128_any_true` asks the one combined vector whether any lane is set,
        //     so one reduction decides whether any of the first 16 lines is nonzero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const any = or4(or4(ne(0), ne(4)), or4(ne(8), ne(12)));
        // ```
        let any = v128_or(v128_or(ne(0), ne(4)), v128_or(ne(8), ne(12)));
        // What:
        //     `return !v128_any_true(any) && l[16] == 0.0 && l[17] == 0.0;` returns true only when
        //     no lane of the first 16 samples differed from zero and both remaining lines 16 and 17
        //     equal zero.
        //     The `!` negates the boolean "any lane was nonzero";
        //     `&&` short-circuits to false at the first nonzero condition.
        // Why:
        //     All 18 lines must be zero for the silent-subband shortcut to preserve every sample bit,
        //     and this combines the vector and scalar parts into that single answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return !anyTrue(any) && l[16] === 0 && l[17] === 0;
        // ```
        return !v128_any_true(any) && l[16] == 0.0 && l[17] == 0.0;
    }
    // What:
    //     The second block is compiled only on targets where the first block is absent.
    //     `return l.iter().all(|&x| return x == 0.0);` walks every line with the iterator,
    //     copies each `f32` out by reference pattern `&x`,
    //     and returns true when the closure `x == 0.0` is true for every element.
    // Why:
    //     The scalar check works on every CPU and stops at the first nonzero line,
    //     which is most of the failing checks because a live subband usually starts loud.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return l.every(x => x === 0);
    // ```
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    return l.iter().all(|&x| return x == 0.0);
}
