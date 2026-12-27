//! What:
//!     The controls of `dashed_outline.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Dashes', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './dashed_outline.ts';
/// ```
use super::*;
/// The drawing of a whole graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw, type Drawing, type Frame } from './drawing.ts';
/// ```
use crate::drawing::{
    Drawing,
    Frame,
    draw,
};
/// A line as a graph shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ShownLine } from './shown_line.ts';
/// ```
use crate::shown_line::ShownLine;
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// A graph with so many lines,
/// of which the last one is no part of a stack.
fn graph(
    count: usize,
    is_stacked: bool,
) -> Shown {
    return Shown {
        title: String::new(),
        lines: (0..count)
            .map(|position| {
                return ShownLine {
                    parts: vec![Part {
                        position,
                        factor: 1.0,
                    }],
                    name: String::new(),
                    about: String::new(),
                    is_counted: position + 1 < count || count == 1,
                    limit: None,
                };
            })
            .collect(),
        headline: None,
        unit: Unit::Percent,
        is_stacked,
        top: Some(100.0),
    };
}

/// A graph over the last hundred seconds.
const FRAME: Frame = Frame {
    width: 200.0,
    height: 100.0,
    span: 100,
};

/// A reading that goes up and down without an order.
fn reading(moment: u64) -> f64 {
    return (moment * 7_919 % 101) as f64;
}

/// Lines that cannot cross stay whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only lines that can cross are dashed', () => ...);
/// ```
#[test]
fn only_lines_that_can_cross_are_dashed() {
    assert_eq!(pattern_of(&graph(1, false), 0), None);
    assert_eq!(pattern_of(&graph(3, false), 0), None);
    assert!(pattern_of(&graph(3, false), 1).is_some());
    assert_eq!(pattern_of(&graph(3, true), 1), None);
    // What stands beside a stack can cross it.
    assert!(pattern_of(&graph(3, true), 2).is_some());
    assert_eq!(pattern_of(&graph(3, true), 9), None);
}

/// After eight lines the colours start over,
/// and the patterns do not start over with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no two lines share a colour and a pattern', () => ...);
/// ```
#[test]
fn no_two_lines_share_a_colour_and_a_pattern() {
    let count: usize = PATTERNS.len() * PATTERNS.len();
    let many: Shown = graph(count + 1, false);
    for one in 0..count {
        for other in one + 1..count {
            let share_a_colour: bool = one % PATTERNS.len() == other % PATTERNS.len();
            assert!(
                !share_a_colour || pattern_of(&many, one) != pattern_of(&many, other),
                "{one} and {other}"
            );
        }
    }
}

/// A line that went on for a while is drawn like one that is drawn for the first time,
/// apart from where its gaps are,
/// and it reaches from edge to edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a kept line reaches from edge to edge', () => ...);
/// ```
#[test]
fn a_kept_line_reaches_from_edge_to_edge() {
    let shown: Shown = graph(2, false);
    let mut history: History = History::new(200);
    let mut dashes: Dashes = Dashes::default();
    for moment in 0..500 {
        history.push([Some(50.0), Some(reading(moment))]);
        let drawing: Drawing = draw(&shown, &history, FRAME, &mut dashes);
        let line: &str = &drawing.lines[1].line;
        // The newest reading is at the right edge in every second.
        assert!(line.ends_with(&end_of(reading(moment))), "{moment}: {line}");
        if moment >= u64::from(FRAME.span) {
            // A gap can lie at the left edge, and the reading behind it is a step further.
            let first: f32 = line[1..]
                .split(' ')
                .next()
                .and_then(|number| return number.parse().ok())
                .expect("a number");
            assert!((0.0..=5.0).contains(&first), "{moment}: {line}");
        }
    }
}

/// How the outline ends with this newest reading.
fn end_of(value: f64) -> String {
    let mut text: String = String::new();
    write_step(
        &mut text,
        ' ',
        PlaceOfText {
            across: FRAME.width,
            down: crate::drawing::down(value, 100.0, FRAME.height),
        },
    );
    // What the first letter was depends on whether a gap is in front of it.
    return text.trim_start().to_string();
}

/// Seconds without a reading stay empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('missing readings stay missing', () => ...);
/// ```
#[test]
fn missing_readings_stay_missing() {
    let shown: Shown = graph(2, false);
    let mut history: History = History::new(200);
    let mut dashes: Dashes = Dashes::default();
    for moment in 0..100 {
        let is_missing: bool = (40..60).contains(&moment);
        history.push([Some(50.0), (!is_missing).then_some(20.0)]);
        draw(&shown, &history, FRAME, &mut dashes);
    }
    let drawing: Drawing = draw(&shown, &history, FRAME, &mut dashes);
    // Every place of the outline as a number of dots from the left.
    for step in drawing.lines[1].line.split(['M', 'L']).skip(1) {
        let across: f32 = step
            .split(' ')
            .next()
            .and_then(|number| return number.parse().ok())
            .expect("a number");
        // Moment 39 is 60 seconds ago, and moment 60 is 39 seconds ago.
        assert!(!(80.5..121.5).contains(&across), "{across}");
    }
}

/// The short piece beside a name starts with ink and stays inside its room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a sample shows the pattern', () => ...);
/// ```
#[test]
fn a_sample_shows_the_pattern() {
    assert_eq!(sample_outline(None, 14.0, 4.0), "");
    assert_eq!(
        sample_outline(dashes(6.0, 3.0), 14.0, 4.0),
        "M0 4L6 4M9 4L14 4"
    );
    assert_eq!(
        sample_outline(dashes_and_dots(7.0, 2.5), 14.0, 4.0),
        "M0 4L7 4M9.5 4L11.5 4"
    );
}
