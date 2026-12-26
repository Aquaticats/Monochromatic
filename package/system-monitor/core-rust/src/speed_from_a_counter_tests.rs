//! What:
//!     The controls of `speed_from_a_counter.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Counters', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './speed_from_a_counter.ts';
/// ```
use super::*;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_speed_is_what_was_added_in_a_second() {
    let mut counters: Counters = Counters::default();
    assert_eq!(counters.per_second("a", 100, 1.0), None);
    assert_eq!(counters.per_second("a", 300, 2.0), Some(100.0));
    // Another counter remembers its own number.
    assert_eq!(counters.per_second("b", 300, 2.0), None);
}

#[test]
fn a_counter_that_starts_over_has_no_speed_once() {
    let mut counters: Counters = Counters::default();
    counters.per_second("a", 100, 1.0);
    assert_eq!(counters.per_second("a", 5, 1.0), None);
    assert_eq!(counters.per_second("a", 6, 1.0), Some(1.0));
}

#[test]
fn no_time_gives_no_speed() {
    let mut counters: Counters = Counters::default();
    counters.per_second("a", 100, 1.0);
    assert_eq!(counters.per_second("a", 200, 0.0), None);
}
