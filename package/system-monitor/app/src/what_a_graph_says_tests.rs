//! What:
//!     The controls of `what_a_graph_says.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('newestText', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_a_graph_says.ts';
/// ```
use super::*;
/// Lines and readings for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { free, line, space, thread, upTo } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    free,
    line,
    space,
    thread,
    up_to,
};
/// The readings of one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Moment } from './monitor.ts';
/// ```
use crate::monitor::Moment;
/// The description of a line and what a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Unit,
};

/// The first graph gets this name.
const CLOCKS: i32 = 0;

/// The second graph gets this one.
const SPACE: i32 = 1;

/// A state after two seconds with two clocks and one pool.
fn after_two_seconds() -> Monitor {
    let mut monitor: Monitor = Monitor::default();
    monitor.take(Moment {
        new_lines: vec![
            line("clock", "Core", Unit::Megahertz, 1),
            line("clock", "Memory", Unit::Megahertz, 1),
            space("tank"),
        ],
        readings: vec![free(1_500.0), free(400.0), up_to(30.0, 120.0)],
        missing: None,
        skipped: 0,
    });
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(3_000.0), None, up_to(60.0, 120.0)],
        missing: None,
        skipped: 0,
    });
    return monitor;
}

/// Values are written with their units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the newest values are written with their units', () => ...);
/// ```
#[test]
fn the_newest_values_are_written_with_their_units() {
    let monitor: Monitor = after_two_seconds();
    assert_eq!(monitor.newest_text(CLOCKS, 0), "3.00 GHz");
    assert_eq!(monitor.newest_text(CLOCKS, 1), NOTHING);
    assert_eq!(monitor.newest_sum_text(SPACE), "50%");
    assert_eq!(monitor.newest_number(CLOCKS, 0), "3.0");
    assert_eq!(monitor.newest_unit(CLOCKS), "GHz");
}

/// A graph or line that does not exist is a dash and never an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what does not exist is a dash', () => ...);
/// ```
#[test]
fn what_does_not_exist_is_a_dash() {
    let mut monitor: Monitor = after_two_seconds();
    assert_eq!(monitor.newest_text(9, 0), NOTHING);
    assert_eq!(monitor.newest_text(CLOCKS, 9), NOTHING);
    assert_eq!(monitor.newest_sum_text(9), NOTHING);
    assert_eq!(monitor.newest_number(9, 0), NOTHING);
    assert_eq!(monitor.newest_unit(9), "");
    assert_eq!(monitor.highest_line(9), 0);
    assert_eq!(monitor.scale_text(9, 1.0, 100.0, 50.0), NOTHING);
    assert_eq!(monitor.text_under(9, 0, 1.0), NOTHING);
    assert_eq!(monitor.text_under(CLOCKS, 9, 1.0), NOTHING);
    assert_eq!(monitor.sum_text_under(9, 1.0), NOTHING);
    assert_eq!(monitor.about(9), "");
    assert_eq!(monitor.down_under(9, 0, 1.0, 100.0, 50.0), -1.0);
    assert_eq!(monitor.down_under(CLOCKS, 9, 1.0, 100.0, 50.0), -1.0);
    assert_eq!(Monitor::default().newest_text(CLOCKS, 0), NOTHING);
}

/// The pointer reads the values of the moment under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the pointer reads the past', () => ...);
/// ```
#[test]
fn the_pointer_reads_the_past() {
    let mut monitor: Monitor = after_two_seconds();
    // One second before the end of a graph of 300 seconds.
    let a_second_ago: f32 = 1.0 - 1.0 / 300.0;
    assert_eq!(monitor.text_under(CLOCKS, 0, a_second_ago), "1.50 GHz");
    assert_eq!(monitor.age_text_under(CLOCKS, a_second_ago), "1 s ago");
    assert_eq!(monitor.age_text_under(CLOCKS, 7.0), "Now");
    // The graph ends at 3 GHz, and 1.5 GHz stands at half its height.
    assert_eq!(
        monitor.down_under(CLOCKS, 0, a_second_ago, 100.0, 101.5),
        50.75
    );
    assert_eq!(monitor.down_under(CLOCKS, 1, 1.0, 100.0, 101.5), -1.0);
}

/// Before the first reading the pointer finds the newest values,
/// and the window can say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('before the first reading the newest values are told', () => ...);
/// ```
#[test]
fn before_the_first_reading_the_newest_values_are_told() {
    let mut monitor: Monitor = after_two_seconds();
    assert!(monitor.has_readings_under(CLOCKS, 1.0));
    assert!(!monitor.has_readings_under(CLOCKS, 0.0));
    assert_eq!(monitor.text_under(CLOCKS, 0, 0.0), "3.00 GHz");
    // No mark stands on a line that is not there.
    assert_eq!(monitor.down_under(CLOCKS, 0, 0.0, 100.0, 101.5), -1.0);
    // The same goes for a night the computer slept.
    monitor.take(Moment {
        new_lines: Vec::new(),
        readings: vec![free(2_000.0), None, None],
        missing: None,
        skipped: 5,
    });
    let in_the_gap: f32 = 1.0 - 3.0 / 300.0;
    assert!(!monitor.has_readings_under(CLOCKS, in_the_gap));
    assert_eq!(monitor.text_under(CLOCKS, 0, in_the_gap), "2.00 GHz");
}

/// A stack tells its sum without the lines that are no part of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sum leaves out what is no part of it', () => ...);
/// ```
#[test]
fn the_sum_leaves_out_what_is_no_part_of_it() {
    let mut waiting: Line = thread(0, "Waiting");
    waiting.adds_up_to = None;
    let mut monitor: Monitor = Monitor::default();
    monitor.take(Moment {
        new_lines: vec![thread(0, "User"), thread(0, "System"), waiting],
        readings: vec![up_to(20.0, 100.0), up_to(10.0, 100.0), up_to(60.0, 100.0)],
        missing: None,
        skipped: 0,
    });
    assert_eq!(monitor.newest_sum_text(0), "30%");
    assert_eq!(monitor.sum_text_under(0, 1.0), "30%");
    assert_eq!(monitor.newest_text(0, 2), "60%");
    // The second line stands on the first one, and the third one at its own height.
    assert_eq!(monitor.down_under(0, 1, 1.0, 100.0, 101.5).round(), 71.0);
    assert_eq!(monitor.down_under(0, 2, 1.0, 100.0, 101.5).round(), 41.0);
    // In a stack the pointer is in the band of a line, and on a line over the stack only when it touches it.
    for (at, line) in [(90.0, 0), (75.0, 1), (43.0, 2), (68.0, 1)] {
        assert_eq!(
            monitor.line_under(0, 1.0, at, 100.0, 101.5),
            Some(line),
            "{at}"
        );
    }
}

/// A small graph shows the fullest disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the highest line is found', () => ...);
/// ```
#[test]
fn the_highest_line_is_found() {
    let mut monitor: Monitor = Monitor::default();
    monitor.take(Moment {
        new_lines: vec![space("a"), space("b"), space("c")],
        readings: vec![up_to(90.0, 1_000.0), up_to(80.0, 100.0), None],
        missing: None,
        skipped: 0,
    });
    // In percent the second one is fuller, although it holds less.
    assert_eq!(monitor.highest_line(0), 1);
}

/// A scale is written in shares of the number at its top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the scale is written in shares of its top', () => ...);
/// ```
#[test]
fn the_scale_is_written_in_shares_of_its_top() {
    let mut monitor: Monitor = after_two_seconds();
    assert_eq!(monitor.scale_text(CLOCKS, 1.0, 100.0, 50.0), "3.00 GHz");
    assert_eq!(monitor.scale_text(CLOCKS, 0.5, 100.0, 50.0), "1.50 GHz");
    assert_eq!(monitor.scale_text(CLOCKS, 0.0, 100.0, 50.0), "0");
    assert_eq!(monitor.scale_text(SPACE, 1.0, 100.0, 50.0), "100%");
    assert_eq!(monitor.span_text(CLOCKS), "5 min");
    assert_eq!(monitor.common_span_text(), "5 min");
}

/// A graph says what it belongs to only when all its lines agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a graph says what it belongs to when all its lines agree', () => ...);
/// ```
#[test]
fn a_graph_says_what_it_belongs_to_when_all_its_lines_agree() {
    let mut monitor: Monitor = after_two_seconds();
    assert_eq!(monitor.about(CLOCKS), "about clock");
    let mut other: Line = line("clock", "Third", Unit::Megahertz, 1);
    other.about = "something else".to_string();
    monitor.take(Moment {
        new_lines: vec![other],
        readings: vec![None, None, None, free(1.0)],
        missing: None,
        skipped: 0,
    });
    assert_eq!(monitor.about(CLOCKS), "");
}

/// Twenty lines are told apart by pointing at one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the line nearest the pointer is found', () => ...);
/// ```
#[test]
fn the_line_nearest_the_pointer_is_found() {
    let mut monitor: Monitor = after_two_seconds();
    // A second ago the clocks were at 1500 and 400, so the first is the upper one.
    let upper: f32 = monitor.down_under(CLOCKS, 0, 0.996, 100.0, 101.5);
    let lower: f32 = monitor.down_under(CLOCKS, 1, 0.996, 100.0, 101.5);
    assert!(upper < lower);
    for (at, line) in [(0.0, 0), (upper + 1.0, 0), (lower - 1.0, 1), (101.0, 1)] {
        assert_eq!(
            monitor.line_under(CLOCKS, 0.996, at, 100.0, 101.5),
            Some(line),
            "{at}"
        );
    }
    // Now only the first has a reading, and it is found however far away it is.
    assert_eq!(
        monitor.line_under(CLOCKS, 1.0, 101.0, 100.0, 101.5),
        Some(0)
    );
    assert_eq!(monitor.line_under(9, 1.0, 0.0, 100.0, 101.5), None);
}
