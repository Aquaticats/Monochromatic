// Monochromatic: the test-only math checks still use all lane operations.
//! Eight `f32`s side by side,
//! for code that is written once and compiled for more
//! than one instruction set.
//!
//! Every operation is the plain one on each value,
//! rounded on its own,
//! so all
//! implementations give the same bits.
//! [`Plain`] is safe code for any CPU and what
//! the tests hold the others to;
//! [`Here`] is what every CPU of the target has.

/// Eight values,
/// and what the encoder does with them.
#[allow(clippy::return_self_not_must_use)]
pub trait Lanes: Copy {
    fn load(from: &[f32; 8]) -> Self;
    fn store(
        self,
        to: &mut [f32; 8],
    );
    #[cfg(test)]
    fn all(x: f32) -> Self;
    fn add(
        self,
        o: Self,
    ) -> Self;
    fn sub(
        self,
        o: Self,
    ) -> Self;
    fn mul(
        self,
        o: Self,
    ) -> Self;
    /// The greater of each two,
    /// `o` if one is NaN.
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self;
    /// Last value first.
    fn reversed(self) -> Self;
    /// Rows to columns.
    #[cfg(test)]
    fn transpose(rows: [Self; 8]) -> [Self; 8];
}

/// [`Lanes`] as an array.
#[derive(Clone, Copy)]
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
pub struct Plain([f32; 8]);

#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
impl Lanes for Plain {
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        return Self(*from);
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        *to = self.0;
    }
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        return Self([x; 8]);
    }
    #[inline(always)]
    fn add(
        mut self,
        o: Self,
    ) -> Self {
        for (a, b) in self.0.iter_mut().zip(o.0) {
            *a += b;
        }
        return self;
    }
    #[inline(always)]
    fn sub(
        mut self,
        o: Self,
    ) -> Self {
        for (a, b) in self.0.iter_mut().zip(o.0) {
            *a -= b;
        }
        return self;
    }
    #[inline(always)]
    fn mul(
        mut self,
        o: Self,
    ) -> Self {
        for (a, b) in self.0.iter_mut().zip(o.0) {
            *a *= b;
        }
        return self;
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        mut self,
        o: Self,
    ) -> Self {
        for (a, b) in self.0.iter_mut().zip(o.0) {
            *a = if *a > b { *a } else { b };
        }
        return self;
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        let [a, b, c, d, e, f, g, h] = self.0;
        return Self([h, g, f, e, d, c, b, a]);
    }
    #[inline(always)]
    #[cfg(test)]
    fn transpose(rows: [Self; 8]) -> [Self; 8] {
        let mut out = [Self([0.0; 8]); 8];
        for (i, out_row) in out.iter_mut().enumerate() {
            for (value, row) in out_row.0.iter_mut().zip(&rows) {
                *value = row.0[i];
            }
        }
        return out;
    }
}

/// [`Lanes`] in the registers every CPU of this target has,
/// so nothing is asked at
/// run time.
/// The compiler turns [`Plain`] into one value at a time there.
#[cfg(target_arch = "x86_64")]
pub type Here = Two<std::arch::x86_64::__m128>;
#[cfg(target_arch = "aarch64")]
pub type Here = Two<std::arch::aarch64::float32x4_t>;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub type Here = Two<std::arch::wasm32::v128>;
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
)))]
pub type Here = Plain;

/// Four values in a register of the target's baseline.
#[allow(dead_code)] // on a target without one
pub trait Four: Copy {
    fn load(from: &[f32; 4]) -> Self;
    fn store(
        self,
        to: &mut [f32; 4],
    );
    fn all(x: f32) -> Self;
    fn add(
        self,
        o: Self,
    ) -> Self;
    fn sub(
        self,
        o: Self,
    ) -> Self;
    fn mul(
        self,
        o: Self,
    ) -> Self;
    fn max(
        self,
        o: Self,
    ) -> Self;
    fn reversed(self) -> Self;
    fn transpose(rows: [Self; 4]) -> [Self; 4];
}

/// [`Lanes`] as two registers of four.
#[allow(dead_code)] // on a target without them
#[derive(Clone, Copy)]
pub struct Two<F>(F, F);

#[allow(clippy::inline_always)] // compiled for its caller's lanes
impl<F: Four> Lanes for Two<F> {
    #[inline(always)]
    fn load(from: &[f32; 8]) -> Self {
        let [a, b, c, d, e, f, g, h] = *from;
        return Self(F::load(&[a, b, c, d]), F::load(&[e, f, g, h]));
    }
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 8],
    ) {
        let (mut low, mut high) = ([0.0; 4], [0.0; 4]);
        self.0.store(&mut low);
        self.1.store(&mut high);
        to[..4].copy_from_slice(&low);
        to[4..].copy_from_slice(&high);
    }
    #[inline(always)]
    #[cfg(test)]
    fn all(x: f32) -> Self {
        return Self(F::all(x), F::all(x));
    }
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.add(o.0), self.1.add(o.1));
    }
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.sub(o.0), self.1.sub(o.1));
    }
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.mul(o.0), self.1.mul(o.1));
    }
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        return Self(self.0.max(o.0), self.1.max(o.1));
    }
    #[inline(always)]
    fn reversed(self) -> Self {
        return Self(self.1.reversed(), self.0.reversed());
    }
    #[inline(always)]
    #[cfg(test)]
    fn transpose(x: [Self; 8]) -> [Self; 8] {
        let [a, b, c, d] = F::transpose([x[0].0, x[1].0, x[2].0, x[3].0]);
        let [e, f, g, h] = F::transpose([x[0].1, x[1].1, x[2].1, x[3].1]);
        let [i, j, k, l] = F::transpose([x[4].0, x[5].0, x[6].0, x[7].0]);
        let [m, n, o, p] = F::transpose([x[4].1, x[5].1, x[6].1, x[7].1]);
        return [
            Self(a, i),
            Self(b, j),
            Self(c, k),
            Self(d, l),
            Self(e, m),
            Self(f, n),
            Self(g, o),
            Self(h, p),
        ];
    }
}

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

#[cfg(test)]
mod tests {
    use super::{
        Here,
        Lanes,
        Plain,
    };

    /// Every operation on `rows`,
    /// as bits.
    fn everything<L: Lanes>(rows: &[[f32; 8]; 8]) -> Vec<u32> {
        let x = rows.each_ref().map(L::load);
        let mut all: Vec<L> = L::transpose(x).to_vec();
        for (a, b) in x.iter().zip(&x[1..]) {
            all.extend([a.add(*b), a.sub(*b), a.mul(*b), a.max(*b), b.max(*a)]);
            all.push(a.reversed());
        }
        all.push(L::all(rows[3][5]));
        let mut bits = Vec::new();
        for l in all {
            let mut out = [0.0; 8];
            l.store(&mut out);
            // Which NaN comes of arithmetic is the CPU's business.
            bits.extend(out.map(|sample| {
                if sample.is_nan() {
                    return u32::MAX;
                } else {
                    return sample.to_bits();
                }
            }));
        }
        return bits;
    }

    #[test]
    fn the_registers_here_do_what_plain_does() {
        let mut state = 1u32;
        for _ in 0..200 {
            let rows = std::array::from_fn(|_| {
                return std::array::from_fn(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    match state >> 28 {
                        0 => return 0.0,
                        1 => return -0.0,
                        2 => return f32::NAN,
                        3 => return f32::INFINITY,
                        4 => return f32::MIN_POSITIVE / 4.0,
                        _ => return f32::from_bits(state.rotate_left(9) & 0xBFFF_FFFF),
                    }
                });
            });
            assert_eq!(everything::<Here>(&rows), everything::<Plain>(&rows));
        }
    }
}
