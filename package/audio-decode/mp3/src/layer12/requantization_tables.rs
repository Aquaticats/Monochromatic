/// Fractional bits of the fixed-point subband samples.
const FRAC_BITS: u32 = 23;
/// `2^-23`:
/// one fixed-point subband unit in the synthesis filterbank's scale
/// (exact,
/// so the scaling adds no rounding).
pub(super) const FRAC_SCALE: f32 = 1.0 / (1u32 << FRAC_BITS) as f32;

/// The three scalefactor mantissas `2^(-k/3)`,
/// `k = 0, 1, 2`,
/// as the float build
/// writes them (FFmpeg's literal digits).
const SCALE_MANT: [f64; 3] = [1.0, 0.7937005259, 0.6299605249];

/// Layer I (and Layer II ungrouped) multipliers,
/// `[bits - 2][scale % 3]`:
/// `norm = 2^bits * 2^23 / (2^bits - 1)`,
/// times `2 * 2^(-k/3)` in f32,
/// then
/// truncated to an integer -- FFmpeg's `scale_factor_mult` in its float build
/// (`MULLx(norm, FIXR(m * 2.0), FRAC_BITS)` = `(float)(m * 2.0) * norm`).
// The f64 -> f32 rounding and the f32 -> integer truncation ARE the reference
// arithmetic; the products are below 2^26, far inside i64.
#[allow(clippy::cast_possible_truncation)]
pub(super) const L1_MULT: [[i64; 3]; 15] = {
    let mut t = [[0i64; 3]; 15];
    let mut i = 0;
    while i < 15 {
        let bits = i + 2;
        let norm = ((1i64 << bits) << FRAC_BITS) / ((1i64 << bits) - 1);
        let mut k = 0;
        while k < 3 {
            t[i][k] = ((SCALE_MANT[k] * 2.0) as f32 * norm as f32) as i64;
            k += 1;
        }
        i += 1;
    }
    t
};

/// Layer II grouped multipliers,
/// `[steps >> 2][scale % 3]` for 3,
/// 5 and 9
/// steps:
/// `round(2^(-k/3) * 4 / steps' * 2^23)` with `steps'` = 3,
/// 5,
/// 9 --
/// FFmpeg's `scale_factor_mult2` (`FIXR_OLD`,
/// computed in double).
// Truncation after `+ 0.5` is the reference's rounding; values are below 2^24.
#[allow(clippy::cast_possible_truncation)]
pub(super) const L2_MULT: [[i32; 3]; 3] = {
    let v = [4.0 / 3.0, 4.0 / 5.0, 4.0 / 9.0];
    let mut t = [[0i32; 3]; 3];
    let mut i = 0;
    while i < 3 {
        let mut k = 0;
        while k < 3 {
            t[i][k] = (SCALE_MANT[k] * v[i] * (1u32 << FRAC_BITS) as f64 + 0.5) as i32;
            k += 1;
        }
        i += 1;
    }
    t
};

#[cfg(test)]
#[path = "requantization_tables_tests.rs"]
mod tests;
