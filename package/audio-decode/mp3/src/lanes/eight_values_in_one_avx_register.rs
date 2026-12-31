//! What:
//!     [`Avx`] is the eight-lane [`Lanes`] implementation that holds all eight `f32` values in one
//!     256-bit x86-64 AVX register `std::arch::x86_64::__m256`,
//!     so one instruction adds,
//!     subtracts or multiplies all eight lanes.
//!     AVX (Advanced Vector Extensions) is a 256-bit floating-point extension that not every x86-64 CPU has;
//!     AVX2 is a later extension that adds integer operations,
//!     and the float instructions here are part of AVX.
//! Why:
//!     On an x86-64 CPU with AVX the alias reduction in `decode/antialias.rs` processes eight spectral
//!     lines per instruction instead of two SSE instructions,
//!     and that is why `Avx` is used only inside `#[target_feature(enable = "avx")]` functions
//!     that the decoder reaches after `isa::use_simd()` has checked the CPU.
//!     A worked example:
//!     the register holds `[1, 2, 3, 4, 5, 6, 7, 8]`;
//!     adding `[10, 20, 30, 40, 50, 60, 70, 80]` returns `[11, 22, 33, 44, 55, 66, 77, 88]` in one `vaddps`,
//!     and reversing turns it into `[8, 7, 6, 5, 4, 3, 2, 1]`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::x86_64 module; there is no Node module for CPU SIMD registers.
//! // A __m256 holds eight Float32 lanes and each intrinsic maps to one AVX instruction.
//! ```

/// What:
///     `super::Lanes` is the parent `lanes` module's eight-lane trait implemented here.
/// Why:
///     The `impl Lanes for Avx` block below must name the contract it implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Lanes } from '../lanes.ts';
/// ```
use super::Lanes;

/// What:
///     `struct Avx(std::arch::x86_64::__m256)` is a tuple struct wrapping one 256-bit AVX register
///     of eight `f32` lanes.
///     The siblings a reader might expect are [`Plain`](super::Plain),
///     an eight-element array,
///     and [`Two`](super::Two),
///     two four-lane baseline registers;
///     `Avx` needs the CPU to have AVX,
///     while those two run on the baseline.
///     The type is only compiled on x86-64 (`#[cfg(target_arch = "x86_64")]`) and derives `Clone, Copy`
///     so operations copy register bits rather than ownership.
/// Why:
///     Naming the AVX type puts the AVX capability check at the callers that enter an AVX function;
///     nothing in this file can detect the CPU,
///     so only code compiled for AVX may use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Avx { constructor(private register: __m256) {} } // only safe inside an AVX function
/// ```
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub struct Avx(
    /// What:
    ///     The single tuple field holds the eight `f32` lanes in one `__m256` AVX register
    ///     (siblings `__m128` holding four floats,
    ///     `[f32; 8]` on the stack and `[f32; 4]` for four lanes);
    ///     the field is private so only the trait methods read or write the register.
    /// Why:
    ///     Every method passes this one register to an AVX intrinsic and wraps the result back into `Avx`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private register: __m256; // eight f32 lanes
    /// ```
    std::arch::x86_64::__m256,
);

/// What:
///     `impl Lanes for Avx` gives the 256-bit AVX register every operation of the [`Lanes`] trait
///     using x86-64 AVX intrinsics.
///     The `#[cfg(target_arch = "x86_64")]` keeps the block and its AVX instructions out of other targets;
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` let each method paste into its caller,
///     which must itself be compiled with AVX so the intrinsic instructions inline there.
///     The loads and stores are of whole `[f32; 8]` arrays by reference at any alignment,
///     and the rest is register arithmetic that needs only AVX.
/// Why:
///     The alias butterfly and tests that name `Avx` get eight-lane operations in one instruction
///     while the rest of the decoder stays on baseline types and never has to ask the CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Avx implements Lanes with 256-bit AVX intrinsics; the caller must have checked AVX.
/// ```
#[cfg(target_arch = "x86_64")]
#[allow(clippy::inline_always)] // compiled for its caller's lanes
impl Lanes for Avx {
    /// What:
    ///     `load` reads eight consecutive `f32` values from the borrowed array `from` into an `Avx`
    ///     with the unaligned 256-bit load `_mm256_loadu_ps`;
    ///     `from.as_ptr()` takes a raw pointer to the first float.
    /// Why:
    ///     The decoder hands the butterfly eight spectral lines in an array;
    ///     one `vmovups` loads all eight.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): Avx { return new Avx(load8Floats(from.dataPtr)); }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        // What:     `Self(unsafe { std::arch::x86_64::_mm256_loadu_ps(from.as_ptr()) })` calls the
        //           AVX intrinsic inside an `unsafe` block, because only the caller's AVX contract makes
        //           the instruction legal and the raw pointer spans eight floats; `Self(...)` then wraps
        //           the returned `__m256` register in an `Avx`. The path uses `::` to name the module,
        //           type or function step by step.
        // Why:      One unaligned 256-bit load copies all eight lanes from the caller's array.
        // SAFETY:   The caller is code compiled with AVX (this type's contract), and `from` is a whole
        //           `[f32; 8]`, so the pointer covers eight valid floats; `_mm256_loadu_ps` reads 32 bytes
        //           at any alignment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(load8Floats(from.dataPtr));
        // ```
        // SAFETY: AVX per this type's contract; `from` is a whole `[f32; 8]` at any alignment.
        return Self(unsafe { std::arch::x86_64::_mm256_loadu_ps(from.as_ptr()) });
    }
    /// What:
    ///     `store` writes the eight lanes of `self` into the borrowed eight-float array `to` with `_mm256_storeu_ps`;
    ///     `to.as_mut_ptr()` takes a raw mutable pointer to the first float.
    /// Why:
    ///     The butterfly's result must land back in the decoder's array for the next stage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void { store8Floats(to.dataPtr, this.register); }
    /// ```
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        // What:     `unsafe { std::arch::x86_64::_mm256_storeu_ps(to.as_mut_ptr(), self.0) }` stores
        //           the private register `self.0` into the destination pointer; `_mm256_storeu_ps`
        //           yields `()`, so there is no `return`.
        // Why:      One 256-bit store writes all eight lanes to the array in lane order.
        // SAFETY:   The caller is code compiled with AVX (this type's contract), and `to` is a whole
        //           `[f32; 8]`, so the mutable pointer covers eight writable floats; `_mm256_storeu_ps`
        //           writes 32 bytes at any alignment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store8Floats(to.dataPtr, this.register);
        // ```
        // SAFETY: AVX per this type's contract; `to` is a whole `[f32; 8]` at any alignment.
        unsafe { std::arch::x86_64::_mm256_storeu_ps(to.as_mut_ptr(), self.0) }
    }
    /// What:
    ///     `all` builds an `Avx` with `x` copied into all eight lanes with `_mm256_set1_ps`;
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests use a broadcast to exercise every operation of `Avx` against `Plain`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): Avx { return new Avx(splat8(x)); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        // What:     `return Self(unsafe { std::arch::x86_64::_mm256_set1_ps(x) })` calls the AVX
        //           broadcast intrinsic and wraps its `__m256` result in an `Avx`.
        // Why:      One register value replaces building an eight-float array and loading it.
        // SAFETY:   The AVX caller contract applies and `_mm256_set1_ps` only builds a register value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(splat8(x));
        // ```
        // SAFETY: AVX per this type's contract; `_mm256_set1_ps` touches no memory.
        return Self(unsafe { std::arch::x86_64::_mm256_set1_ps(x) });
    }
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o` with the AVX instruction `_mm256_add_ps`,
    ///     each of the eight additions rounding independently to `f32`.
    /// Why:
    ///     The alias butterfly adds eight lanes per step;
    ///     one AVX instruction does the work of two SSE ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: Avx): Avx { return new Avx(add8(this.register, o.register)); }
    /// ```
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // What:     `return Self(unsafe { std::arch::x86_64::_mm256_add_ps(self.0, o.0) })` adds the
        //           two private registers lane by lane and wraps the result register in `Avx`.
        // Why:      One instruction adds all eight lanes with the scalar code's rounding.
        // SAFETY:   The caller is code compiled with AVX; `_mm256_add_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(add8(this.register, o.register));
        // ```
        // SAFETY: AVX per this type's contract; `_mm256_add_ps` only reads registers.
        return Self(unsafe { std::arch::x86_64::_mm256_add_ps(self.0, o.0) });
    }
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o` with `_mm256_sub_ps`,
    ///     each subtraction rounding independently.
    /// Why:
    ///     The butterfly subtracts the weighted upper lines from the weighted lower ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: Avx): Avx { return new Avx(sub8(this.register, o.register)); }
    /// ```
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // What:     `return Self(unsafe { std::arch::x86_64::_mm256_sub_ps(self.0, o.0) })` subtracts
        //           the second register's lanes from the first's and wraps the result.
        // Why:      One instruction subtracts all eight lanes with the scalar code's rounding.
        // SAFETY:   The caller is code compiled with AVX; `_mm256_sub_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(sub8(this.register, o.register));
        // ```
        // SAFETY: AVX per this type's contract; `_mm256_sub_ps` only reads registers.
        return Self(unsafe { std::arch::x86_64::_mm256_sub_ps(self.0, o.0) });
    }
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o` with `_mm256_mul_ps`,
    ///     each product rounding independently.
    /// Why:
    ///     The butterfly multiplies eight lines by eight weights in one instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: Avx): Avx { return new Avx(mul8(this.register, o.register)); }
    /// ```
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // What:     `return Self(unsafe { std::arch::x86_64::_mm256_mul_ps(self.0, o.0) })` multiplies
        //           the two registers lane by lane and wraps the product.
        // Why:      One instruction multiplies all eight lanes with the scalar code's rounding.
        // SAFETY:   The caller is code compiled with AVX; `_mm256_mul_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(mul8(this.register, o.register));
        // ```
        // SAFETY: AVX per this type's contract; `_mm256_mul_ps` only reads registers.
        return Self(unsafe { std::arch::x86_64::_mm256_mul_ps(self.0, o.0) });
    }
    /// What:
    ///     `max` returns the lane-by-lane greater value with `_mm256_max_ps`,
    ///     choosing `o`'s lane when either side is NaN or the two are equal (including `+0.0` and `-0.0`);
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests compare the AVX maximum rule with [`Plain`](super::Plain)'s test oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: Avx): Avx { return new Avx(max8(this.register, o.register)); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // What:     `return Self(unsafe { std::arch::x86_64::_mm256_max_ps(self.0, o.0) })` calls the
        //           256-bit maximum instruction, whose rule returns its second operand `o` for a NaN or
        //           equal lane, and wraps the result.
        // Why:      One instruction matches `Plain::max`'s NaN and signed-zero outcome across eight lanes.
        // SAFETY:   The caller is code compiled with AVX; `_mm256_max_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Avx(max8(this.register, o.register));
        // ```
        // SAFETY: AVX per this type's contract; `_mm256_max_ps` only reads registers.
        return Self(unsafe { std::arch::x86_64::_mm256_max_ps(self.0, o.0) });
    }
    /// What:
    ///     `reversed` returns the eight lanes in reverse order:
    ///     `_mm256_permute2f128_ps::<0x01>` swaps the two 128-bit halves and
    ///     `_mm256_permute_ps::<0x1B>` reverses the four lanes inside each half.
    ///     A worked example:
    ///     `[1, 2, 3, 4, 5, 6, 7, 8]` becomes `[5, 6, 7, 8, 1, 2, 3, 4]` after the half swap,
    ///     then `[8, 7, 6, 5, 4, 3, 2, 1]` after the per-half reverse.
    /// Why:
    ///     The alias butterfly reverses the eight lines below a subband edge so each pairs with its
    ///     matching upper line;
    ///     two AVX shuffles reverse all eight lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): Avx {
    ///   const swapped = permute2f128(this.register, this.register, 0x01);
    ///   return new Avx(permute4(swapped, 0x1B));
    /// }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        /// What:
        ///     `use std::arch::x86_64::{ _mm256_permute_ps, _mm256_permute2f128_ps };` brings
        ///     the two AVX shuffle functions into this function's scope;
        ///     `use` is a local import,
        ///     and the braces list two names from one module.
        /// Why:
        ///     The body below calls both shuffles once,
        ///     so naming them locally keeps the code short.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// import { permute4, permute2f128 } from 'std/arch/x86_64';
        /// ```
        use std::arch::x86_64::{
            _mm256_permute_ps,
            _mm256_permute2f128_ps,
        };
        // What:     `let swapped = _mm256_permute2f128_ps::<0x01>(self.0, self.0);` is an AVX
        //           register permutation whose immediate `0x01` selects the high 128-bit half for the
        //           low destination half and the low 128-bit half for the high destination half;
        //           `_mm256_permute_ps::<0x1B>(swapped)` then reverses the four lanes within each half
        //           (`0x1B` selects lanes 3, 2, 1, 0), wrapping the result in `Avx`.
        // Why:      Swapping halves and reversing each half is a full eight-lane reverse in two instructions.
        // SAFETY:   The caller is code compiled with AVX; both instructions only read their register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const swapped = permute2f128(this.register, this.register, 0x01);
        // return new Avx(permute4(swapped, 0x1B));
        // ```
        // SAFETY: AVX per this type's contract; both shuffles only read `self.0`.
        return Self(unsafe {
            let swapped = _mm256_permute2f128_ps::<0x01>(self.0, self.0);
            _mm256_permute_ps::<0x1B>(swapped)
        });
    }
    /// What:
    ///     `transpose` turns eight input `Avx` rows into eight `Avx` columns:
    ///     output row `j` holds lane `j` of every input row.
    ///     It unpacks pairs of lanes (`_mm256_unpacklo_ps`,
    ///     `_mm256_unpackhi_ps`),
    ///     shuffles four-lane groups (`_mm256_shuffle_ps`) and joins 128-bit halves
    ///     (`_mm256_permute2f128_ps`),
    ///     all spelled out because a closure inside this method
    ///     would be compiled for the baseline target rather than with AVX.
    ///     A worked example:
    ///     row `r` holds `[8r, 8r+1, ..., 8r+7]`;
    ///     output column `j` holds `[j, 8+j, 16+j, 24+j, 32+j, 40+j, 48+j, 56+j]`.
    /// Why:
    ///     The lane test harness transposes a random eight-by-eight grid so every lane position
    ///     passes through all implementations of [`Lanes`].
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(x: Avx[]): Avx[] {
    ///   const [ab, ab2] = [unpackLow(x[0], x[1]), unpackHigh(x[0], x[1])];
    ///   // ... four pairs of rows, then shuffle and join halves as below ...
    ///   return [col0, col1, col2, col3, col4, col5, col6, col7];
    /// }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn transpose(x: [Self; 8]) -> [Self; 8] {
        /// What:
        ///     the `use` line imports four AVX shuffles from `std::arch::x86_64` and gives each a short local alias:
        ///     `halves` for the 128-bit half join,
        ///     `fours` for the four-lane shuffle,
        ///     `high` and `low` for the lane-pair unpackers.
        /// Why:
        ///     The body below writes the whole eight-by-eight transpose as nested calls;
        ///     the short aliases keep each line readable while still naming the intrinsic.
        /// Gotcha:
        ///     A closure around these shuffles would be compiled for the baseline target instead of with AVX,
        ///     so the stages are spelled out and all of them stay in this AVX function.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// import { permute2f128 as halves, shuffle as fours, unpackHi as high, unpackLo as low } from 'std/arch/x86_64';
        /// ```
        use std::arch::x86_64::{
            _mm256_permute2f128_ps as halves,
            _mm256_shuffle_ps as fours,
            _mm256_unpackhi_ps as high,
            _mm256_unpacklo_ps as low,
        };
        // What:     The first eight `let` lines unpack pairs of input rows: `low(x[i], x[i+1])`
        //           interleaves the low lanes within each 128-bit half and `high(...)` the high lanes,
        //           producing `ab/ab2` (rows 0,1), `cd/cd2` (rows 2,3), `ef/ef2` (rows 4,5) and `gh/gh2`
        //           (rows 6,7); the next four `let (a, b)` lines shuffle those pairs with `fours::<0x44>`
        //           and `fours::<0xEE>` into eight intermediate registers `a` to `h`.
        //           The final `return` array joins each pair of intermediates with `halves::<0x20>` for
        //           low 128-bit halves and `halves::<0x31>` for high halves, producing the eight columns.
        // Why:      Each stage doubles the number of row pairs combined, ending with all eight rows in
        //           every output column, and spelling the shuffles out keeps them inside this AVX function.
        // SAFETY:   The caller is code compiled with AVX and `x` is a `[Self; 8]` array of registers;
        //           every instruction here only reads its register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [ab, ab2] = [low(x[0], x[1]), high(x[0], x[1])];
        // // ... the same for rows 2..7 ...
        // const [a, b] = [fours(ab, cd, 0x44), fours(ab, cd, 0xEE)];
        // // ... and the remaining shuffle/return lines ...
        // ```
        // SAFETY: AVX per this type's contract; `x` holds eight registers and every shuffle reads registers.
        unsafe {
            let (ab, ab2) = (low(x[0].0, x[1].0), high(x[0].0, x[1].0));
            let (cd, cd2) = (low(x[2].0, x[3].0), high(x[2].0, x[3].0));
            let (ef, ef2) = (low(x[4].0, x[5].0), high(x[4].0, x[5].0));
            let (gh, gh2) = (low(x[6].0, x[7].0), high(x[6].0, x[7].0));
            let (a, b) = (fours::<0x44>(ab, cd), fours::<0xEE>(ab, cd));
            let (c, d) = (fours::<0x44>(ab2, cd2), fours::<0xEE>(ab2, cd2));
            let (e, f) = (fours::<0x44>(ef, gh), fours::<0xEE>(ef, gh));
            let (g, h) = (fours::<0x44>(ef2, gh2), fours::<0xEE>(ef2, gh2));
            return [
                Self(halves::<0x20>(a, e)),
                Self(halves::<0x20>(b, f)),
                Self(halves::<0x20>(c, g)),
                Self(halves::<0x20>(d, h)),
                Self(halves::<0x31>(a, e)),
                Self(halves::<0x31>(b, f)),
                Self(halves::<0x31>(c, g)),
                Self(halves::<0x31>(d, h)),
            ];
        }
    }
}
