//! The unit tests of the timestamp reading and writing.

use crate::time_text::{
    MS_PER_MINUTE,
    publish_time_cutoff,
};

/// 2026-10-29T12:00:00Z in milliseconds,
/// derived once from the same calendar the code under test implements,
/// checked against JavaScript's `Date.parse('2026-10-29T12:00:00Z')` when the tests were written.
const NOON_2026_10_29: i64 = 1_793_275_200_000;

#[test]
fn the_cutoff_is_now_minus_the_age_in_cargos_shape() {
    let one_day_minutes: u64 = 1440;
    assert_eq!(
        publish_time_cutoff(NOON_2026_10_29, one_day_minutes),
        "2026-10-28T12:00:00Z"
    );
    assert_eq!(
        publish_time_cutoff(NOON_2026_10_29 + MS_PER_MINUTE, 1),
        "2026-10-29T12:00:00Z"
    );
}
