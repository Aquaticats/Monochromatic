//! Four values in one x86-64 SSE register.
use super::Four;

// SAFETY (all of it): SSE is baseline on x86_64. The loads and
// stores are of whole `[f32; 4]`, by reference, at any alignment.
#[cfg(target_arch = "x86_64")]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::x86_64::__m128 {
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_loadu_ps(from.as_ptr()) }
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 4],
    ) {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { _mm_storeu_ps(to.as_mut_ptr(), self) }
    }
    #[inline(always)]
    fn all(x: f32) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_set1_ps(x) }
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_add_ps(self, o) }
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_sub_ps(self, o) }
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_mul_ps(self, o) }
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_max_ps(self, o) }
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe { return _mm_shuffle_ps::<0x1B>(self, self) }
    }
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        use std::arch::x86_64::*;
        // SAFETY: see the `impl`.
        unsafe {
            let (ab, ab2) = (_mm_unpacklo_ps(x[0], x[1]), _mm_unpackhi_ps(x[0], x[1]));
            let (cd, cd2) = (_mm_unpacklo_ps(x[2], x[3]), _mm_unpackhi_ps(x[2], x[3]));
            return [
                _mm_movelh_ps(ab, cd),
                _mm_movehl_ps(cd, ab),
                _mm_movelh_ps(ab2, cd2),
                _mm_movehl_ps(cd2, ab2),
            ];
        }
    }
}
