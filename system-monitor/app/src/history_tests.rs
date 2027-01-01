//! What:
//!     The controls of `history.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('History', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './history.ts';
/// ```
use super::*;

/// A history with three moments of two lines:
/// 1 and 10,
/// 2 and nothing,
/// 3 and 30.
fn three_moments(limit: usize) -> History {
    let mut history: History = History::new(limit);
    history.push([Some(1.0), Some(10.0)]);
    history.push([Some(2.0), None]);
    history.push([Some(3.0), Some(30.0)]);
    return history;
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_reading_stays_at_its_moment_and_a_missing_one_is_a_gap() {
    let history: History = three_moments(10);
    assert_eq!(history.moments(), 3);
    assert_eq!(history.at(0, 0), 1.0);
    assert_eq!(history.at(0, 2), 3.0);
    assert!(history.at(1, 1).is_nan());
    assert_eq!(history.at(1, history.moments() - 1), 30.0);
}

#[test]
fn what_was_never_read_is_a_gap() {
    let history: History = three_moments(10);
    assert!(history.at(0, 3).is_nan());
    assert!(history.at(0, 4).is_nan());
    assert!(history.at(7, 0).is_nan());
    assert!(history.at(7, 0).is_nan());
}

#[test]
fn a_line_found_later_has_no_past() {
    let mut history: History = three_moments(10);
    history.push([Some(4.0), Some(40.0), Some(400.0)]);
    assert_eq!(history.at(2, 3), 400.0);
    assert!(history.at(2, 2).is_nan());
    assert_eq!(history.at(1, 0), 10.0);
}

#[test]
fn a_line_that_is_gone_leaves_a_gap() {
    let mut history: History = three_moments(10);
    history.push([Some(4.0)]);
    assert!(history.at(1, history.moments() - 1).is_nan());
    assert_eq!(history.at(1, 2), 30.0);
}

#[test]
fn the_oldest_readings_go_when_there_are_too_many() {
    let mut history: History = three_moments(2);
    assert!(history.at(0, 0).is_nan());
    assert_eq!(history.at(0, 1), 2.0);
    history.keep(1);
    assert!(history.at(0, 1).is_nan());
    assert_eq!(history.at(0, 2), 3.0);
    history.keep(5);
    history.push([Some(4.0), Some(40.0)]);
    assert_eq!(history.at(0, 2), 3.0);
}

#[test]
fn a_night_asleep_is_a_gap_no_longer_than_what_is_kept() {
    let mut history: History = three_moments(4);
    history.skip(2);
    assert_eq!(history.moments(), 5);
    assert!(history.at(0, history.moments() - 1).is_nan());
    assert_eq!(history.at(0, 2), 3.0);
    history.skip(u64::MAX);
    assert_eq!(history.moments(), 9);
    assert!(history.at(0, 2).is_nan());
}

/// The first moment can be told twice,
/// and stays one moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the newest moment can be told again', () => ...);
/// ```
#[test]
fn the_newest_moment_can_be_told_again() {
    let mut history: History = History::new(10);
    history.replace_the_newest([Some(1.0)]);
    history.push([Some(2.0), None]);
    // A line can be found in between.
    history.replace_the_newest([Some(3.0), Some(4.0), Some(5.0)]);
    assert_eq!(history.moments(), 2);
    assert_eq!(history.at(0, 0), 1.0);
    assert_eq!(history.at(0, 1), 3.0);
    assert_eq!(history.at(1, 1), 4.0);
    assert_eq!(history.at(2, 1), 5.0);
    assert!(history.at(1, 0).is_nan());
}
