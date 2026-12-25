//! What:
//!     The controls of `amounts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('written', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './amounts.ts';
/// ```
use super::*;
/// The round number at the top of a scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { roundTop } from './scale.ts';
/// ```
use crate::scale::round_top;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn every_unit_is_written_as_a_person_reads_it() {
    for (unit, value, text) in [
        (Unit::Percent, 0.0, "0%"),
        (Unit::Percent, 3.44, "3.4%"),
        (Unit::Percent, 37.4, "37%"),
        (Unit::Bytes, 0.0, "0 B"),
        (Unit::Bytes, 1_023.0, "1023 B"),
        (Unit::Bytes, 1_024.0, "1.00 KiB"),
        (Unit::Bytes, 16_500_000_000.0, "15.4 GiB"),
        (Unit::BytesPerSecond, 157_286_400.0, "150 MiB/s"),
        (Unit::TimesPerSecond, 0.5, "0.5/s"),
        (Unit::TimesPerSecond, 1_234.0, "1,234/s"),
        (Unit::Celsius, 54.6, "55 °C"),
        (Unit::Megahertz, 800.0, "800 MHz"),
        (Unit::Megahertz, 4_350.0, "4.35 GHz"),
        (Unit::Watts, 7.25, "7.2 W"),
        (Unit::Watts, 165.0, "165 W"),
        (Unit::TurnsPerMinute, 1_200.0, "1,200 RPM"),
        (Unit::Tasks, 0.52, "0.52"),
        (Unit::Tasks, 12.34, "12.3"),
    ] {
        assert_eq!(written(unit, value), text);
    }
}

#[test]
fn an_amount_moves_to_the_next_unit_before_it_needs_four_digits() {
    assert_eq!(written(Unit::Bytes, 1_023.7 * 1_024.0), "1.00 MiB");
    assert_eq!(written(Unit::Bytes, 9.996 * 1_024.0), "10.0 KiB");
    // Nothing comes after the last unit.
    assert_eq!(written(Unit::Bytes, 2.0 * 1_024f64.powi(6)), "2048 PiB");
}

#[test]
fn commas_stand_after_each_three_digits() {
    for (value, text) in [
        (12.0, "12"),
        (123.0, "123"),
        (1_234.0, "1,234"),
        (1_234_567.0, "1,234,567"),
    ] {
        assert_eq!(with_commas(value), text);
    }
}

#[test]
fn a_missing_reading_is_a_dash() {
    assert_eq!(written(Unit::Watts, f64::NAN), NOTHING);
}

/// Numbers beside each other are written in the unit of the largest,
/// and a small one never looks like nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('numbers beside each other share a unit', () => ...);
/// ```
#[test]
fn numbers_beside_each_other_share_a_unit() {
    /// A mebibyte in bytes.
    const MIB: f64 = 1_024.0 * 1_024.0;
    for (unit, highest, values, unit_text) in [
        (
            Unit::BytesPerSecond,
            175.0 * MIB,
            vec![
                (175.0 * MIB, "175"),
                (2.14 * MIB, "2.1"),
                (9_000.0, "<0.1"),
                (0.0, "0"),
            ],
            "MiB/s",
        ),
        (Unit::Bytes, 900.0, vec![(900.0, "900")], "B"),
        (
            Unit::Megahertz,
            2_400.0,
            vec![(2_400.0, "2.4"), (96.0, "0.1")],
            "GHz",
        ),
        (Unit::Megahertz, 900.0, vec![(900.0, "900")], "MHz"),
        (Unit::Celsius, 55.4, vec![(55.4, "55"), (-5.0, "-5")], "°C"),
        (
            Unit::TurnsPerMinute,
            1_234.0,
            vec![(1_234.0, "1,234"), (0.0, "0")],
            "RPM",
        ),
        (Unit::Percent, 52.0, vec![(52.0, "52"), (3.0, "3.0")], "%"),
        (
            Unit::TimesPerSecond,
            27_850.0,
            vec![(27_850.0, "27,850")],
            "/s",
        ),
        (Unit::Watts, 35.0, vec![(35.0, "35")], "W"),
        (
            Unit::Tasks,
            156.0,
            vec![(156.0, "156"), (f64::NAN, NOTHING)],
            "",
        ),
    ] {
        assert_eq!(unit_alike(unit, highest), unit_text);
        for (value, text) in values {
            assert_eq!(number_alike(unit, value, highest), text, "{unit:?}");
        }
    }
}

/// The numbers of a scale fit into the room for them,
/// whatever its top is,
/// unless their kind is known to outgrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the numbers of a scale fit into their room', () => ...);
/// ```
#[test]
fn the_numbers_of_a_scale_fit_into_their_room() {
    const HALF: f64 = 0.5;
    for (unit, highest) in [
        (Unit::Percent, 100.0),
        (Unit::Bytes, 9e15),
        (Unit::BytesPerSecond, 9e12),
        (Unit::Celsius, 150.0),
        (Unit::Megahertz, 9_000.0),
        // The usual ones of the kinds that can get longer.
        (Unit::TimesPerSecond, 80_000.0),
        (Unit::Watts, 800.0),
        (Unit::TurnsPerMinute, 8_000.0),
        (Unit::Tasks, 900.0),
    ] {
        let room: usize = room_on_a_scale(unit).chars().count();
        let mut value: f64 = 0.001;
        while value < highest {
            let top: f64 = round_top(unit, value);
            for number in [top, top * HALF] {
                let text: String = written(unit, number);
                assert!(text.chars().count() <= room, "{unit:?}: {text}");
            }
            value *= 1.3;
        }
    }
}
