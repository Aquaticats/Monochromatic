use super::{
    L1_MULT,
    L2_MULT,
};
use crate::layer12::subband_sample_requantization::{
    l1_unscale,
    l2_unscale_group,
};

#[test]
fn multiplier_tables_match_ffmpeg_float_build() {
    // Spot values: 3-step grouping at k = 0 is round(4/3 * 2^23).
    assert_eq!(L2_MULT[0][0], 11184811);
    assert_eq!(L2_MULT[2][0], 3728270);
    // Layer I, 2-bit samples: norm = 4 * 2^23 / 3 = 11184810, times 2.0.
    assert_eq!(L1_MULT[0][0], 22369620);
    // Full scale: the largest 16-bit mantissa at scalefactor 0 is 2.0
    // (2^24 in Q23), to within the multiplier's rounding.
    let top = l1_unscale(15, 0xFFFF, 0);
    assert!((top - (1 << 24)).abs() < 1024, "{top}");
    // A mid-tread zero stays zero.
    assert_eq!(l1_unscale(3, 7, 10), 0);
    assert_eq!(l2_unscale_group(9, 4, 0), 0);
}
