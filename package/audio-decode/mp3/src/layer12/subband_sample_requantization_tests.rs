#[cfg(target_arch = "x86_64")]
use super::read_twelfth_avx2;
use super::{
    Field,
    read_twelfth_plain,
    requantize,
};
use crate::bitio::BitReader;
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};
use crate::layer12::layer2_allocation_tables::{
    QUANT_BITS,
    QUANT_STEPS,
};
use crate::layer12::requantization_tables::FRAC_SCALE;
use crate::layer12::subband_sample_requantization::{
    l1_unscale,
    l2_unscale_group,
};

/// Every codeword of every class at every scalefactor,
/// against the integer
/// arithmetic it stands for.
#[test]
#[allow(clippy::cast_possible_truncation)]
fn fields_requantize_as_the_integer_forms_do() {
    for q in 0..17 {
        let bits = u32::from(QUANT_BITS[q].unsigned_abs());
        let steps = QUANT_STEPS[q];
        for s in (0..64u8).step_by(if cfg!(miri) { 31 } else { 1 }) {
            let f = Field::new(q, [s, 63 - s], 0, 0, true);
            let stride = if cfg!(miri) {
                997
            } else {
                1 + (1 << bits) / 1024
            };
            for v in (0..1u32 << bits).step_by(stride) {
                let word = |value: u32| return u64::from(value) << (64 - f.width);
                let (levels, expected): (_, [[i32; 2]; 3]) = if f.levels.is_empty() {
                    let level = f.read(word(v))[2];
                    let expected_row =
                        [s, 63 - s].map(|scale| return l1_unscale(bits - 1, v, scale));
                    ([level; 3], [expected_row; 3])
                } else {
                    let digits = [v % steps, v / steps % steps, v / steps / steps];
                    let expected_rows = digits.map(|digit| {
                        return [s, 63 - s]
                            .map(|scale| return l2_unscale_group(steps, digit, scale));
                    });
                    (f.read(word(v)), expected_rows)
                };
                for (level, expected_row) in levels.into_iter().zip(expected) {
                    for (scale, expected_level) in f.scale.into_iter().zip(expected_row) {
                        let got = requantize(level, scale);
                        let expected_value = expected_level as f32 * FRAC_SCALE;
                        assert_eq!(got.to_bits(), expected_value.to_bits(), "q {q} s {s} v {v}");
                    }
                }
            }
        }
    }
}

/// The register form against the plain one,
/// for every class,
/// over bits of all kinds
/// and past the end of them.
#[cfg(target_arch = "x86_64")]
#[test]
fn twelfths_match_in_avx2() {
    if !std::is_x86_feature_detected!("avx2") {
        return;
    }
    let mut st = 0x9E37_79B9u32;
    let mut next = || {
        st ^= st << 13;
        st ^= st >> 17;
        st ^= st << 5;
        return st;
    };
    for round in 0..if cfg!(miri) { 2 } else { 400 } {
        let data: Vec<u8> = (0..next() % 300)
            .map(|_| return (next() >> 24) as u8 | if round % 5 == 0 { 0xF0 } else { 0 })
            .collect();
        let fields: Vec<Field> = (0..54)
            .map(|i| {
                let scales = [next() % 64, next() % 64].map(|scale| {
                    return u8::try_from(scale).expect("scale below 64 fits in u8");
                });
                let shared = next() % 2 == 0;
                let ch = if shared { 0 } else { i & 1 };
                return Field::new(
                    next() as usize % 17,
                    scales,
                    i / 2 * SUBBAND_LINES,
                    ch,
                    shared,
                );
            })
            .collect();
        let (mut a, mut b) = (BitReader::new(&data), BitReader::new(&data));
        let mut got = [[0f32; GRANULE_LINES]; 2];
        let mut want = got;
        for v in (0..SUBBAND_LINES).step_by(3) {
            // SAFETY: AVX2 was just detected.
            unsafe { read_twelfth_avx2(&mut a, &fields, &mut got, v) };
            read_twelfth_plain(&mut b, &fields, &mut want, v);
        }
        assert_eq!(a.bit_pos(), b.bit_pos());
        let bits = |t: &[[f32; GRANULE_LINES]; 2]| return t.map(|c| return c.map(f32::to_bits));
        assert_eq!(bits(&got), bits(&want), "round {round}");
    }
}
