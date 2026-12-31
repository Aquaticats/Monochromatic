/// Fill the `2^(bits - len)` slots whose top `len` bits are `prefix`.
pub(super) fn fill(
    lut: &mut [u16],
    bits: u32,
    prefix: u32,
    len: u32,
    e: u16,
) {
    let shift = bits - len;
    let start = (prefix as usize) << shift;
    lut[start..start + (1usize << shift)].fill(e);
}

/// The sign bits of a pair or quad follow its codeword MSB-first,
/// one per
/// non-zero value,
/// in value order.
/// `mags` are the magnitudes and `signs` the `s`
/// sign bits;
/// returns the signed values.
pub(super) fn apply_signs<const N: usize>(
    mags: [i32; N],
    signs: u32,
    s: u32,
) -> [i32; N] {
    let mut out = mags;
    let mut k = s;
    for v in &mut out {
        if *v != 0 {
            k -= 1;
            if (signs >> k) & 1 == 1 {
                *v = -*v;
            }
        }
    }
    return out;
}
