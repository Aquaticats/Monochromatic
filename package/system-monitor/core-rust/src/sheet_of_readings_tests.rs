//! What:
//!     The controls of `sheet_of_readings.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Sheet', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './sheet_of_readings.ts';
/// ```
use super::*;

/// A line with this key.
fn line(key: &str) -> Line {
    return Line {
        key: key.to_string(),
        name: String::new(),
        about: String::new(),
        unit: crate::a_line::Unit::Watts,
        adds_up_to: None,
        shares_of_the_whole: 1,
        is_used_space: false,
        is_headline: false,
        first_graph: crate::a_line::FirstGraph {
            key: String::new(),
            title: String::new(),
            stacked: false,
            starts_hidden: false,
            place: crate::a_line::FirstPlace::default(),
        },
    };
}

/// A reading without a natural end.
fn reading(value: f64) -> Reading {
    return Reading {
        value,
        top: None,
    };
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_line_keeps_its_position_and_loses_its_reading_with_each_moment() {
    let mut sheet: Sheet = Sheet::default();
    sheet.put(line("a"), reading(1.0));
    sheet.put(line("b"), reading(2.0));
    sheet.start_a_new_moment();
    sheet.put(line("b"), reading(3.0));
    assert_eq!(sheet.lines().len(), 2);
    assert_eq!(sheet.readings(), [None, Some(reading(3.0))]);
    assert!(sheet.knows("a"));
    assert!(!sheet.knows("c"));
}

#[test]
fn a_number_that_is_none_is_left_out() {
    let mut sheet: Sheet = Sheet::default();
    sheet.put(line("a"), reading(f64::NAN));
    sheet.put(line("a"), reading(f64::INFINITY));
    assert_eq!(sheet.lines(), []);
}

/// A line can be there before its first number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line can wait for its first number', () => ...);
/// ```
#[test]
fn a_line_can_wait_for_its_first_number() {
    let mut sheet: Sheet = Sheet::default();
    sheet.put_when_known(line("disk/read"), None);
    assert_eq!(sheet.lines().len(), 1);
    assert_eq!(sheet.readings(), [None]);
    let known: Reading = Reading {
        value: 7.0,
        top: None,
    };
    sheet.put_when_known(line("disk/read"), Some(known));
    assert_eq!(sheet.readings(), [Some(known)]);
    // A moment without a number takes nothing away.
    sheet.put_when_known(line("disk/read"), None);
    assert_eq!(sheet.lines().len(), 1);
}
