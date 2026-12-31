use crate::frame::SUBBAND_LINES;

/// Whether every line of a subband is `±0.0`.
#[inline]
pub(super) fn silent(l: &[f32; SUBBAND_LINES]) -> bool {
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        use std::arch::wasm32::*;
        let z = f32x4_splat(0.0);
        // SAFETY: four-float loads at 0, 4, 8 and 12 inside the 18.
        let ne = |at: usize| return f32x4_ne(unsafe { v128_load(l.as_ptr().add(at).cast()) }, z);
        let any = v128_or(v128_or(ne(0), ne(4)), v128_or(ne(8), ne(12)));
        return !v128_any_true(any) && l[16] == 0.0 && l[17] == 0.0;
    }
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    return l.iter().all(|&x| return x == 0.0);
}
