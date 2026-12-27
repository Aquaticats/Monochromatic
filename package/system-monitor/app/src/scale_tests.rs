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
fn a_scale_ends_at_a_round_number() {
    for (highest, top) in [
        (1_001.0, 1_200.0),
        (1_300.0, 1_500.0),
        (2_000.0, 2_000.0),
        (2_001.0, 2_500.0),
        (5_100.0, 6_000.0),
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
        (600.0 * MEBIBYTE, 600.0 * MEBIBYTE),
        (801.0 * MEBIBYTE, 1_024.0 * MEBIBYTE),
        (1_100.0 * MEBIBYTE, 1.2 * BYTES_STEP * MEBIBYTE),
    ] {
        assert_eq!(round_top(Unit::BytesPerSecond, highest), top);
        assert_eq!(round_top(Unit::Bytes, highest), top);
    }
}

/// Above the least scale of a unit no graph stays more than a third empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a scale is never much higher than its readings', () => ...);
/// ```
#[test]
fn a_scale_is_never_much_higher_than_its_readings() {
    for unit in [Unit::BytesPerSecond, Unit::TimesPerSecond, Unit::Megahertz] {
        let mut highest: f64 = floor(unit);
        while highest < 1e12 {
            let top: f64 = round_top(unit, highest);
            assert!(top >= highest, "{unit:?} {highest}");
            // A hair more than a third, because 1,024 is a little more than 1,000.
            assert!(top <= highest * 1.37, "{unit:?} {highest}: {top}");
            highest *= 1.013;
        }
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
