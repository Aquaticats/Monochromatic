//! Eight values held in a plain array,
//! the safe oracle for the other lane types.
#[cfg(any(
    test,
    not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))
))]
use super::Lanes;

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
