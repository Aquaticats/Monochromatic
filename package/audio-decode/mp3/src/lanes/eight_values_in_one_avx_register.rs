//! Eight values in one x86-64 AVX register.
use super::Lanes;

/// [`Lanes`] in one AVX register.
///
/// Only code compiled for AVX may use it,
/// which is for whoever names the type to
/// see to:
/// nothing here can tell.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub struct Avx(std::arch::x86_64::__m256);

// SAFETY (all of it): the loads and stores are of whole `[f32; 8]`, by reference,
// at any alignment. The rest is arithmetic, which only needs the CPU to have AVX:
// `Avx` is named in `masking::judge_avx2` and in tests that check for it.
#[cfg(target_arch = "x86_64")]
#[allow(clippy::inline_always)] // compiled for its caller's lanes
impl Lanes for Avx {
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_loadu_ps(from.as_ptr()) });
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        // SAFETY: see the `impl`.
        unsafe { std::arch::x86_64::_mm256_storeu_ps(to.as_mut_ptr(), self.0) }
    }
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_set1_ps(x) });
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_add_ps(self.0, o.0) });
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_sub_ps(self.0, o.0) });
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_mul_ps(self.0, o.0) });
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // SAFETY: see the `impl`.
        return Self(unsafe { std::arch::x86_64::_mm256_max_ps(self.0, o.0) });
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        use std::arch::x86_64::{
            _mm256_permute_ps,
            _mm256_permute2f128_ps,
        };
        // SAFETY: see the `impl`.
        return Self(unsafe {
            let swapped = _mm256_permute2f128_ps::<0x01>(self.0, self.0);
            _mm256_permute_ps::<0x1B>(swapped)
        });
    }
    #[inline(always)]
    #[cfg(test)]
    fn transpose(x: [Self; 8]) -> [Self; 8] {
        // Pairs of lanes, then pairs of those, then halves. All spelled out: a
        // closure would be compiled for the baseline.
        use std::arch::x86_64::{
            _mm256_permute2f128_ps as halves,
            _mm256_shuffle_ps as fours,
            _mm256_unpackhi_ps as high,
            _mm256_unpacklo_ps as low,
        };
        // SAFETY: see the `impl`.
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
