//! What:
//!     The controls of `what_a_scale_says.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('scaleText', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './what_a_scale_says.ts';
/// ```
use super::*;
/// Lines and readings for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { free, line, space, upTo } from './lines_for_tests.ts';
/// ```
use crate::lines_for_tests::{
    free,
    line,
    space,
    up_to,
};
/// The readings of one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Moment } from './what_was_read.ts';
/// ```
use crate::what_was_read::Moment;

/// The first graph gets this name.
const CLOCK: i32 = 0;

/// The second graph gets this one.
const SPACE: i32 = 1;

/// And the third this one.
const FAN: i32 = 2;

/// A state after one second with a clock,
/// a pool and a fan of this speed.
fn with_a_fan_at(speed: f64) -> Monitor {
    let mut monitor: Monitor = Monitor::default();
    monitor.take(Moment {
        new_lines: vec![
            line("clock", "Core", Unit::Megahertz, 1),
            space("tank"),
            line("fan", "Speed", Unit::TurnsPerMinute, 60),
        ],
        readings: vec![free(3_000.0), up_to(60.0, 120.0), free(speed)],
        missing: None,
        skipped: 0,
        is_the_last_once_more: false,
    });
    return monitor;
}

/// A scale is written in shares of the number at its top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the scale is written in shares of its top', () => ...);
/// ```
#[test]
fn the_scale_is_written_in_shares_of_its_top() {
    let mut monitor: Monitor = with_a_fan_at(4_100.0);
    for (graph, share, text) in [
        (CLOCK, 1.0, "3.00 GHz"),
        (CLOCK, 0.5, "1.50 GHz"),
        (CLOCK, 0.0, "0"),
        (SPACE, 1.0, "100%"),
        (FAN, 1.0, "5,000 RPM"),
        // There is no such graph.
        (9, 1.0, NOTHING),
    ] {
        assert_eq!(monitor.scale_text(graph, share, 100.0, 50.0), text);
    }
}

/// The room beside a graph has the usual length of its numbers.
/// Only a number that is longer makes it grow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the room for the scale grows only for longer numbers', () => ...);
/// ```
#[test]
fn the_room_for_the_scale_grows_only_for_longer_numbers() {
    let monitor: Monitor = with_a_fan_at(4_100.0);
    for (graph, text) in [
        (CLOCK, "0.00 GHz"),
        (SPACE, "100%"),
        (FAN, "1,000 RPM"),
        (9, ""),
    ] {
        assert_eq!(monitor.room_for_the_scale(graph), text);
    }
    let faster: Monitor = with_a_fan_at(18_000.0);
    assert_eq!(faster.room_for_the_scale(FAN), "20,000 RPM");
}
