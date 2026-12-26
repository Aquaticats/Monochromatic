//! What:
//!     The controls of `scale.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('roundTop', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './scale.ts';
/// ```
use super::*;

/// One mebibyte.
const MEBIBYTE: f64 = BYTES_STEP * BYTES_STEP;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_scale_ends_at_one_digit_with_zeros() {
    for (highest, top) in [
        (1_001.0, 2_000.0),
        (2_000.0, 2_000.0),
        (2_001.0, 3_000.0),
        (5_200.0, 6_000.0),
        (6_400.0, 8_000.0),
        (99_999.0, 100_000.0),
    ] {
        assert_eq!(round_top(Unit::Megahertz, highest), top);
    }
}

#[test]
fn amounts_are_round_in_their_own_unit() {
    for (highest, top) in [
        (6.5 * MEBIBYTE, 8.0 * MEBIBYTE),
        (401.0 * MEBIBYTE, 500.0 * MEBIBYTE),
        (600.0 * MEBIBYTE, 1_024.0 * MEBIBYTE),
        (1_100.0 * MEBIBYTE, 2.0 * BYTES_STEP * MEBIBYTE),
    ] {
        assert_eq!(round_top(Unit::BytesPerSecond, highest), top);
        assert_eq!(round_top(Unit::Bytes, highest), top);
    }
}

#[test]
fn a_quiet_line_does_not_fill_the_graph() {
    for (unit, top) in [
        (Unit::Percent, 100.0),
        (Unit::Bytes, MEBIBYTE),
        (Unit::BytesPerSecond, MEBIBYTE),
        (Unit::TimesPerSecond, 10.0),
        (Unit::Celsius, 100.0),
        (Unit::Megahertz, 1_000.0),
        (Unit::Watts, 50.0),
        (Unit::TurnsPerMinute, 1_000.0),
        (Unit::Tasks, 1.0),
    ] {
        assert_eq!(round_top(unit, 0.0), top, "{unit:?}");
    }
}
