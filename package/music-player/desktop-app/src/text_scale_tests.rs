//! Tests of the system text scale table:
//! the identity at 100 percent,
//! Google's non-linear curve at larger scales,
//! and the linear ends below 103 percent and above 200 percent.

/// Imports the table,
/// its common sizes and the conversion through it from the library's scale module.
use crate::text_scale::{
    SP_SIZES,
    scaled_px,
    table_for_factor,
};

/// What:
/// `close` compares two measured pixel values with the tolerance single-precision arithmetic on the scale leaves.
/// Why:
/// the curve is computed in `f32`,
/// as Android computes it,
/// and an equality check on the last bit would fail over a rounding step that changes no pixel.
fn close(
    got: f32,
    wanted: f32,
) {
    assert!((got - wanted).abs() < 0.001, "got {got}, wanted {wanted}");
}

/// At 100 percent every common size maps to itself,
/// so no pixel changes.
#[test]
fn at_100_percent_the_table_is_the_identity() {
    assert_eq!(table_for_factor(1.0), SP_SIZES);
    for size in SP_SIZES {
        assert_eq!(scaled_px(size, &table_for_factor(1.0)), size);
    }
}

/// At 200 percent 12 becomes 24,
/// 14 becomes 26 and 22 becomes 35,
/// the values Android's non-linear table gives.
#[test]
fn at_200_percent_the_table_grows_like_android() {
    let table = table_for_factor(2.0);
    assert_eq!(
        table,
        [16.0, 20.0, 24.0, 26.0, 30.0, 34.0, 36.0, 38.0, 100.0]
    );
    assert_eq!(scaled_px(12.0, &table), 24.0);
    assert_eq!(scaled_px(14.0, &table), 26.0);
    assert_eq!(scaled_px(22.0, &table), 35.0);
}

/// At 130 percent the table is Google's 1.3 row:
/// 14 becomes 18.8.
#[test]
fn at_130_percent_14_becomes_18_8() {
    let table = table_for_factor(1.3);
    close(table[3], 18.8);
    close(scaled_px(14.0, &table), 18.8);
}

/// At 105 percent the table is Google's 1.05 row:
/// 14 becomes 14.8,
/// which is less than 14 times 1.05 would be.
#[test]
fn at_105_percent_14_becomes_14_8() {
    let table = table_for_factor(1.05);
    close(table[3], 14.8);
    close(scaled_px(14.0, &table), 14.8);
}

/// At 103.5 percent there is no row below its key yet,
/// so the size stays linear,
/// as Android's lookup does when the lower neighbour is missing.
#[test]
fn at_103_5_percent_stays_linear_before_the_first_row() {
    close(scaled_px(14.0, &table_for_factor(1.035)), 14.0 * 1.035);
}

/// At 125 percent the table interpolates between Google's 1.2 and 1.3 rows:
/// 14 sits halfway between 17.2 and 18.8.
#[test]
fn at_125_percent_14_interpolates_between_neighbouring_rows() {
    let table = table_for_factor(1.25);
    close(table[3], 18.0);
    close(scaled_px(14.0, &table), 18.0);
}

/// Below 103 percent and above 200 percent every size scales by the factor itself.
#[test]
fn below_103_and_above_200_percent_the_scale_is_linear() {
    close(scaled_px(14.0, &table_for_factor(0.9)), 12.6);
    close(scaled_px(14.0, &table_for_factor(2.5)), 35.0);
    close(scaled_px(22.0, &table_for_factor(2.5)), 55.0);
}

/// An invalid factor falls back to 100 percent instead of hiding or exploding text.
#[test]
fn a_non_positive_factor_stays_at_100_percent() {
    assert_eq!(table_for_factor(0.0), SP_SIZES);
    assert_eq!(table_for_factor(-1.0), SP_SIZES);
    assert_eq!(table_for_factor(f32::NAN), SP_SIZES);
}
