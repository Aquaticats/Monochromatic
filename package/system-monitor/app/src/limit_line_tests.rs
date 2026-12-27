//! What:
//!     The controls of `limit_line.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('limitLine', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './limit_line.ts';
/// ```
use super::*;
/// Parts of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Part, type ShownLine } from './shown_line.ts';
/// ```
use crate::shown_line::{
    Part,
    ShownLine,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// A graph whose lines have these limits.
/// Stacked lines share `top`.
fn graph(
    limits: &[Option<f64>],
    is_stacked: bool,
    top: Option<f64>,
) -> Shown {
    let mut lines: Vec<ShownLine> = Vec::new();
    for (position, limit) in limits.iter().enumerate() {
        lines.push(ShownLine {
            parts: vec![Part {
                position,
                factor: 1.0,
            }],
            name: String::new(),
            about: String::new(),
            is_counted: true,
            limit: *limit,
        });
    }
    return Shown {
        title: String::new(),
        lines,
        headline: None,
        unit: Unit::Celsius,
        is_stacked,
        top,
    };
}

/// The line after these newest readings.
fn after(
    shown: &Shown,
    readings: &[Option<f64>],
) -> Option<LimitLine> {
    let mut history: History = History::new(10);
    // What was before the newest reading has no say.
    history.push(readings.iter().map(|_reading| return Some(1_000.0)));
    history.push(readings.iter().copied());
    return limit_line(shown, &history);
}

/// Grey up to nine tenths,
/// red at the limit and above it,
/// and in between in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the line turns from nine tenths of the limit on', () => ...);
/// ```
#[test]
fn the_line_turns_from_nine_tenths_of_the_limit_on() {
    let shown: Shown = graph(&[Some(200.0)], false, Some(200.0));
    for (value, turned) in [
        (0.0, 0.0),
        (180.0, 0.0),
        (190.0, 0.5),
        (200.0, 1.0),
        (230.0, 1.0),
    ] {
        let line: LimitLine = after(&shown, &[Some(value)]).expect("a graph with a limit");
        assert!((line.turned - turned).abs() < 1e-6, "{value}: {line:?}");
        assert_eq!(line.limit, 200.0);
    }
}

/// Of several lines the one closest to its own limit decides,
/// and not the one with the largest number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the line closest to its limit decides', () => ...);
/// ```
#[test]
fn the_line_closest_to_its_limit_decides() {
    let shown: Shown = graph(&[Some(110.0), Some(80.0), None], false, None);
    let line: LimitLine =
        after(&shown, &[Some(82.0), Some(80.0), Some(500.0)]).expect("a graph with a limit");
    assert_eq!((line.turned, line.limit), (1.0, 80.0));
}

/// Lines on top of each other fill one limit together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stack fills its limit together', () => ...);
/// ```
#[test]
fn a_stack_fills_its_limit_together() {
    let limits: [Option<f64>; 2] = [Some(100.0), Some(100.0)];
    let halves: [Option<f64>; 2] = [Some(50.0), Some(50.0)];
    let stack: LimitLine =
        after(&graph(&limits, true, Some(100.0)), &halves).expect("a graph with a limit");
    assert_eq!(stack.turned, 1.0);
    let beside: LimitLine =
        after(&graph(&limits, false, Some(100.0)), &halves).expect("a graph with a limit");
    assert_eq!(beside.turned, 0.0);
}

/// A missing reading is close to nothing,
/// and without a limit there is nothing to be close to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('nothing is guessed', () => ...);
/// ```
#[test]
fn nothing_is_guessed() {
    assert_eq!(
        after(&graph(&[Some(100.0)], false, Some(100.0)), &[None]),
        None
    );
    assert_eq!(after(&graph(&[None], false, None), &[Some(99.0)]), None);
    assert_eq!(
        after(&graph(&[Some(0.0)], false, Some(0.0)), &[Some(0.0)]),
        None
    );
    assert_eq!(
        limit_line(
            &graph(&[Some(100.0)], false, Some(100.0)),
            &History::new(10)
        ),
        None
    );
}
