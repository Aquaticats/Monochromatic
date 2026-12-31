//! Four values in one AArch64 NEON register.
use super::Four;

// SAFETY (all of it): NEON is baseline on AArch64. The loads and
// stores are of whole `[f32; 4]`, by reference, at any alignment.
#[cfg(target_arch = "aarch64")]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::aarch64::float32x4_t {
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vld1q_f32(from.as_ptr()) }
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 4],
    ) {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vst1q_f32(to.as_mut_ptr(), self) }
    }
    #[inline(always)]
    fn all(x: f32) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vdupq_n_f32(x) }
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vaddq_f32(self, o) }
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vsubq_f32(self, o) }
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe { vmulq_f32(self, o) }
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe {
            // Not `vmaxq_f32`, which has its own rules for NaN and for two zeros.
            vbslq_f32(vcgtq_f32(self, o), self, o)
        }
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe {
            let pairs = vrev64q_f32(self);
            vextq_f32::<2>(pairs, pairs)
        }
    }
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        use std::arch::aarch64::*;
        // SAFETY: see the `impl`.
        unsafe {
            let (ab, ab2) = (vzip1q_f32(x[0], x[1]), vzip2q_f32(x[0], x[1]));
            let (cd, cd2) = (vzip1q_f32(x[2], x[3]), vzip2q_f32(x[2], x[3]));
            let low = |a, b| vcombine_f32(vget_low_f32(a), vget_low_f32(b));
            let high = |a, b| vcombine_f32(vget_high_f32(a), vget_high_f32(b));
            [low(ab, cd), high(ab, cd), low(ab2, cd2), high(ab2, cd2)]
        }
    }
}
