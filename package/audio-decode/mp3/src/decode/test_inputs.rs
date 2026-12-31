//! Inputs and comparisons shared by the SIMD oracle tests.
/// Inputs a decoder can be fed when the stream is hostile:
/// signed zeros,
/// denormals,
/// the edges of the finite range,
/// infinities and NaN,
/// between
/// ordinary values at magnitudes from 1e-30 to 1e+8.
pub fn hostile(
    seed: u32,
    i: usize,
) -> f32 {
    let mut st = seed
        .wrapping_mul(2_654_435_761)
        .wrapping_add(i as u32 * 40_503);
    st ^= st >> 13;
    st = st.wrapping_mul(0x5bd1_e995);
    st ^= st >> 15;
    let sign = if st & 1 == 0 { 1.0 } else { -1.0 };
    match st % 20 {
        0 => return -0.0,
        1 => return 0.0,
        2 => return sign * f32::from_bits(st >> 9),
        3 => return sign * f32::MIN_POSITIVE,
        4 => return sign * 3.0e38,
        5 => return sign * f32::MAX,
        6 if seed % 8 == 0 => return sign * f32::INFINITY,
        7 if seed % 8 == 1 => return f32::NAN,
        _ => return f32::from_bits((st & 0x807f_ffff) | (((st >> 23) % 130 + 27) << 23)),
    }
}

/// Bit-identical,
/// except that two NaNs match whatever their payloads.
pub fn same(
    a: f32,
    b: f32,
) -> bool {
    return a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
}
/// The signed zero whose product with `c` is `-0.0`:
/// a sum of such
/// products is `+0.0` from a `+0.0` start and `-0.0` from a `-0.0` start.
pub fn negative_zero_times(c: f32) -> f32 {
    if c.is_sign_negative() {
        return 0.0;
    } else {
        return -0.0;
    }
}
