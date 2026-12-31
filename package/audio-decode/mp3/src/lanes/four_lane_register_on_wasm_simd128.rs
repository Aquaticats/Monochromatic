//! Four values in one WebAssembly simd128 register.
use super::Four;

// SAFETY (all of it): the `simd128` feature is on. The loads and
// stores are of whole `[f32; 4]`, by reference, at any alignment.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::wasm32::v128 {
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { v128_load(from.as_ptr().cast()) }
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 4],
    ) {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { v128_store(to.as_mut_ptr().cast(), self) }
    }
    #[inline(always)]
    fn all(x: f32) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { f32x4_splat(x) }
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { f32x4_add(self, o) }
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { f32x4_sub(self, o) }
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { f32x4_mul(self, o) }
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe {
            // Not `f32x4_max`, which has its own rules for NaN and for two zeros.
            v128_bitselect(self, o, f32x4_gt(self, o))
        }
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe { i32x4_shuffle::<3, 2, 1, 0>(self, self) }
    }
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        use std::arch::wasm32::*;
        // SAFETY: see the `impl`.
        unsafe {
            let (ab, ab2) = (
                i32x4_shuffle::<0, 4, 1, 5>(x[0], x[1]),
                i32x4_shuffle::<2, 6, 3, 7>(x[0], x[1]),
            );
            let (cd, cd2) = (
                i32x4_shuffle::<0, 4, 1, 5>(x[2], x[3]),
                i32x4_shuffle::<2, 6, 3, 7>(x[2], x[3]),
            );
            [
                i64x2_shuffle::<0, 2>(ab, cd),
                i64x2_shuffle::<1, 3>(ab, cd),
                i64x2_shuffle::<0, 2>(ab2, cd2),
                i64x2_shuffle::<1, 3>(ab2, cd2),
            ]
        }
    }
}
