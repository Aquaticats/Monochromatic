//! What the comparison of first windows does with the times of its turns,
//! with times written down instead of measured,
//! so no compositor is needed.

/// The crate under test.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
/// Why:
///     The speed tests of the window programs write it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '../dist/final/node/index.mjs';
/// ```
#[cfg(target_os = "linux")]
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;
/// The span of time.
/// What:
///     `Duration` is an amount of time.
/// Why:
///     The written turns are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
#[cfg(target_os = "linux")]
use std::time::Duration;

/// What:
///     Gives each side its written milliseconds in order and records which side was asked.
///     `&[u64]` lends a list of whole numbers of 64 bits;
///     `Vec<headless::Side>` is the record.
/// Why:
///     A test states the turns and reads the order back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareWritten(subject: number[], control: number[], mostTimes: number): [Comparison, Side[]]
/// ```
#[cfg(target_os = "linux")]
fn compare_written(
    subject: &[u64],
    control: &[u64],
    most_times: f64,
) -> (headless::Comparison, Vec<headless::Side>) {
    // What:     `.iter()` walks the list; `.copied()` makes each borrowed number a number. `mut` lets the walk advance.
    // Why:      Each turn takes the next written time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subjectTimes = subject[Symbol.iterator]();
    // ```
    let mut subject_times = subject.iter().copied();
    // The control's written times.
    let mut control_times = control.iter().copied();
    // Which side each turn was for, in order.
    let mut asked: Vec<headless::Side> = Vec::new();
    // What:     `while let Some(side) = ...` repeats while a side is next. Each turn is recorded with its side and takes
    //           that side's next written time; `.expect` fails a turn past the written ones.
    // Why:      The comparison sees only times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let side = turns.nextSide(); side !== undefined; side = turns.nextSide()) { turns.record(side, next(side)); }
    // ```
    let mut turns: headless::TurnsSoFar = headless::TurnsSoFar::new(most_times);
    while let Some(side) = turns.next_side() {
        asked.push(side);
        let written: Option<u64> = match side {
            headless::Side::Subject => subject_times.next(),
            headless::Side::Control => control_times.next(),
        };
        turns.record(
            side,
            Duration::from_millis(written.expect("a written time for this turn")),
        );
    }
    // What the turns came to.
    let comparison: headless::Comparison = turns.comparison();
    // Both are handed back as a pair.
    return (comparison, asked);
}

/// The first turn of each side warms caches and is not counted,
/// the fastest counted turns make the ratio,
/// and the side that goes first alternates.
#[cfg(target_os = "linux")]
#[test]
fn the_fastest_counted_turns_are_compared_and_the_first_turn_of_each_side_is_not_counted() {
    // A slow first turn of each, then five counted ones.
    let (comparison, asked) =
        compare_written(&[900, 30, 20, 40, 50, 60], &[900, 12, 15, 10, 11, 13], 3.0);
    // What:     `assert_eq!` fails when the two differ.
    // Why:      Twenty over ten, after five turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(comparison.ratio).toBe(2);
    // ```
    assert_eq!(comparison.ratio, 2.0);
    assert_eq!(comparison.subject.len(), headless::TURNS);
    // What:     `use headless::Side::{Control, Subject}` names both values without their type here.
    // Why:      The order reads as a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // 'subject' and 'control' are already plain strings.
    // ```
    use headless::Side::{
        Control,
        Subject,
    };
    assert_eq!(
        asked,
        vec![
            Subject, Control, Subject, Control, Control, Subject, Subject, Control, Control,
            Subject, Subject, Control,
        ]
    );
}

/// A comparison over its bound takes more turns,
/// and a later faster turn brings it within the bound.
#[cfg(target_os = "linux")]
#[test]
fn a_comparison_over_its_bound_goes_on_until_a_turn_brings_it_within() {
    // The subject is slow for five counted turns and fast on the seventh.
    let (comparison, _asked) = compare_written(
        &[50, 50, 50, 50, 50, 50, 50, 10],
        &[10, 10, 10, 10, 10, 10, 10, 10],
        2.0,
    );
    assert_eq!(comparison.ratio, 1.0);
    assert_eq!(comparison.subject.len(), 7);
}

/// A comparison that stays over its bound stops at the most turns and keeps the ratio that fails it.
#[cfg(target_os = "linux")]
#[test]
fn a_comparison_that_stays_over_its_bound_stops_at_the_most_turns() {
    // What:     `vec![50; n]` is a list of `n` times 50.
    // Why:      One written time for each turn and the warm one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slow = Array(n).fill(50);
    // ```
    let slow: Vec<u64> = vec![50; headless::TURNS_AT_MOST + 1];
    // The control's steady times.
    let steady: Vec<u64> = vec![10; headless::TURNS_AT_MOST + 1];
    let (comparison, _asked) = compare_written(&slow, &steady, 2.0);
    assert_eq!(comparison.ratio, 5.0);
    assert_eq!(comparison.subject.len(), headless::TURNS_AT_MOST);
}
