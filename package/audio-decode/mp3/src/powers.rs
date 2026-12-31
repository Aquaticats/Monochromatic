//! The powers both halves of the codec look up:
//! `2^(n/16)`,
//! which every gain and
//! scalefactor comes to,
//! and `level^(4/3)`,
//! the power law of the quantizer.
//!
//! Every value is bit for bit what [`dpowf`](Det::dpowf) gives.

use std::sync::OnceLock;

use crate::dmath::Det;

/// One more than the largest level a stream can hold:
/// 15 and 13 `linbits`.
pub const LEVELS: usize = 8207;
/// Levels in the table that is always built.
/// The full one takes a million
/// instructions,
/// as much as decoding thirty frames,
/// and few streams need it.
pub const LOW: usize = 256;
/// Levels in the table for the loud streams that go past [`LOW`].
pub const MID: usize = 2048;

/// `2^(k/16)`,
/// the half as [`dpowf`](Det::dpowf) rounds it in every power but `2^0.5` itself.
const SIXTEENTHS: [f64; 16] = [
    f64::from_bits(0x3FF0_0000_0000_0000),
    f64::from_bits(0x3FF0_B558_6CF9_890F),
    f64::from_bits(0x3FF1_72B8_3C7D_517B),
    f64::from_bits(0x3FF2_387A_6E75_6238),
    f64::from_bits(0x3FF3_06FE_0A31_B715),
    f64::from_bits(0x3FF3_DEA6_4C12_3422),
    f64::from_bits(0x3FF4_BFDA_D536_2A27),
    f64::from_bits(0x3FF5_AB07_DD48_5429),
    f64::from_bits(0x3FF6_A09E_667F_3BCC),
    f64::from_bits(0x3FF7_A114_73EB_0187),
    f64::from_bits(0x3FF8_ACE5_422A_A0DC),
    f64::from_bits(0x3FF9_C491_82A3_F090),
    f64::from_bits(0x3FFA_E89F_995A_D3AE),
    f64::from_bits(0x3FFC_199B_DD85_529C),
    f64::from_bits(0x3FFD_5818_DCFB_A487),
    f64::from_bits(0x3FFE_A4AF_A2A4_90DA),
];

/// `2^(n/16)` for `n` in `-16_352..16_384`,
/// where the result is a normal number.
#[inline]
pub const fn exp2_16(n: i32) -> f64 {
    debug_assert!(n >= -16_352 && n < 16_384);
    let whole = f64::from_bits(((1023 + (n >> 4)) as u64) << 52);
    if n == 8 {
        return std::f64::consts::SQRT_2;
    }
    return SIXTEENTHS[(n & 15) as usize] * whole;
}

/// `level^(4/3)` for the levels below [`LOW`].
#[inline]
pub fn low() -> &'static [f64; LOW] {
    static T: OnceLock<[f64; LOW]> = OnceLock::new();
    return T.get_or_init(|| return std::array::from_fn(four_thirds));
}

/// `level^(4/3)` for the levels below [`MID`].
#[inline]
pub fn mid() -> &'static [f64; MID] {
    static T: OnceLock<Box<[f64; MID]>> = OnceLock::new();
    return T.get_or_init(|| return longer(low()));
}

/// `level^(4/3)` for every level.
#[inline]
pub fn all() -> &'static [f64; LEVELS] {
    static T: OnceLock<Box<[f64; LEVELS]>> = OnceLock::new();
    return T.get_or_init(|| return longer(mid()));
}

/// The table that goes on from `start`.
#[allow(clippy::unnecessary_box_returns)] // up to 64 KB, kept for good
fn longer<const N: usize>(start: &[f64]) -> Box<[f64; N]> {
    let mut all = start.to_vec();
    all.extend((start.len()..N).map(four_thirds));
    return all.try_into().expect("one entry a level");
}

/// `level^(4/3)`,
/// from `low` (the table of [`low`]) if it is there.
#[inline]
pub fn power(
    low: &[f64; LOW],
    level: u32,
) -> f64 {
    match low.get(level as usize) {
        Some(&p) => return p,
        None => return high(level as usize),
    }
}

#[cold]
#[inline(never)]
fn high(level: usize) -> f64 {
    let table: &[f64] = if level < MID { mid() } else { all() };
    return table
        .get(level)
        .copied()
        .unwrap_or_else(|| return four_thirds(level));
}

fn four_thirds(level: usize) -> f64 {
    return (level as f64).dpowf(4.0 / 3.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Past every exponent the tables made with it hold.
    #[test]
    fn exp2_16_is_dpowf() {
        for n in -4096..=4096 {
            let want = 2f64.dpowf(f64::from(n) / 16.0);
            assert_eq!(exp2_16(n).to_bits(), want.to_bits(), "2^({n}/16)");
        }
    }

    #[test]
    fn both_level_tables_are_the_power_law() {
        for level in 0..LEVELS + 2 {
            let want = four_thirds(level).to_bits();
            assert_eq!(power(low(), level as u32).to_bits(), want, "level {level}");
        }
    }
}
