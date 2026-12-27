//! What:
//!     The controls of `drawing.rs`,
//!     and how long a drawing may take.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('draw', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './drawing.ts';
/// ```
use super::*;
/// How far a line stays away from the edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HALF_A_LINE } from './scale.ts';
/// ```
use crate::scale::HALF_A_LINE;
/// One line as it is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Part, type ShownLine } from './shown_line.ts';
/// ```
use crate::shown_line::{
    Part,
    ShownLine,
};
/// The answers that have to agree with what is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { momentUnder, topOfTheScale } from './values_of_a_graph.ts';
/// ```
use crate::values_of_a_graph::{
    moment_under,
    top_of_the_scale,
};
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;
/// What:
///     Times work at two sizes of its input,
///     and fails the test when the time grew much faster than the input.
/// Why:
///     A limit in seconds cannot tell a slow program from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// What:
///     `Instant` is a moment on a clock that never goes back,
///     and `Duration` a span of time.
/// Why:
///     The speed test measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// This many lines of a graph.
fn lines(
    count: usize,
    stacked: bool,
    top: Option<f64>,
) -> Shown {
    return Shown {
        title: String::new(),
        headline: None,
        lines: (0..count)
            .map(|position| {
                return ShownLine {
                    parts: vec![Part {
                        position,
                        factor: 1.0,
                    }],
                    name: String::new(),
                    about: String::new(),
                    is_counted: true,
                    limit: top,
                };
            })
            .collect(),
        unit: Unit::Megahertz,
        is_stacked: stacked,
        top,
    };
}

/// Three moments of two lines,
/// where the second line misses the second moment.
fn two_lines() -> History {
    let mut history: History = History::new(100);
    history.push([Some(0.0), Some(100.0)]);
    history.push([Some(50.0), None]);
    history.push([Some(100.0), Some(20.0)]);
    return history;
}

/// A graph 100 dots wide with room for a little more than 100 dots of height,
/// so that no place falls exactly between two twelfths,
/// over the last two seconds.
const FRAME: Frame = Frame {
    width: 100.0,
    height: 100.04 + 2.0 * HALF_A_LINE,
    span: 2,
};

/// A drawing without anything from the second before.
fn draw_once(
    shown: &Shown,
    history: &History,
    frame: Frame,
) -> Drawing {
    return draw(shown, history, frame, &mut Dashes::default());
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn the_newest_moment_is_at_the_right_edge() {
    let drawing: Drawing = draw_once(&lines(1, false, Some(100.0)), &two_lines(), FRAME);
    assert_eq!(drawing.lines[0].line, "M0 100.8L50 50.8L100 0.8");
    assert_eq!(drawing.lines[0].band, "");
    assert_eq!(drawing.top, 100.0);
}

#[test]
fn a_program_that_just_started_fills_the_graph_from_the_right() {
    let frame: Frame = Frame {
        span: 4,
        ..FRAME
    };
    let drawing: Drawing = draw_once(&lines(1, false, Some(100.0)), &two_lines(), frame);
    assert_eq!(drawing.lines[0].line, "M50 100.8L75 50.8L100 0.8");
}

#[test]
fn a_stacked_line_stands_on_the_ones_below_it() {
    let drawing: Drawing = draw_once(&lines(2, true, Some(200.0)), &two_lines(), FRAME);
    // 0 + 100, 50 + nothing, 100 + 20 of 200.
    assert_eq!(drawing.lines[1].line, "M0 50.8L50 75.8L100 40.8");
    assert_eq!(
        drawing.lines[1].band,
        "M0 50.8L50 75.8L100 40.8L100 50.8L50 75.8L0 100.8Z"
    );
    // The zero line is at 100.8, and the lowest band goes past the edge of the graph below it.
    assert_eq!(
        drawing.lines[0].band,
        "M0 100.8L50 75.8L100 50.8L100 102.8L50 102.8L0 102.8Z"
    );
}

#[test]
fn a_moment_without_any_reading_is_a_gap_in_a_stack_too() {
    let mut history: History = two_lines();
    history.skip(1);
    assert!(sum_at(&lines(2, true, None), &history, 2, 3).is_nan());
    let drawing: Drawing = draw_once(&lines(2, true, Some(200.0)), &history, FRAME);
    assert_eq!(drawing.lines[0].line, "M0 75.8L50 50.8");
}

/// A line that is no part of the sum starts at zero and has nothing below it,
/// and the stack does not grow by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line beside a stack is drawn from zero', () => ...);
/// ```
#[test]
fn a_line_beside_a_stack_is_drawn_from_zero() {
    let mut both: Shown = lines(2, true, Some(100.0));
    both.lines[1].is_counted = false;
    let drawing: Drawing = draw_once(&both, &two_lines(), FRAME);
    assert_eq!(drawing.lines[1].line, "M0 0.8M100 80.8");
    assert_eq!(drawing.lines[1].band, "");
    assert_eq!(sum_at(&both, &two_lines(), 2, 2), 100.0);
    // Without a natural end it still has to fit.
    let mut history: History = two_lines();
    history.push([Some(1_000.0), Some(2_500.0)]);
    both.top = None;
    assert_eq!(draw_once(&both, &history, FRAME).top, 2_500.0);
}

#[test]
fn without_a_natural_end_the_highest_reading_decides() {
    let mut history: History = two_lines();
    history.push([Some(1_500.0), Some(1_000.0)]);
    assert_eq!(
        draw_once(&lines(2, false, None), &history, FRAME).top,
        1_500.0
    );
    assert_eq!(
        draw_once(&lines(2, true, None), &history, FRAME).top,
        2_500.0
    );
}

#[test]
fn a_reading_above_its_limit_is_seen_above_it() {
    let mut history: History = two_lines();
    history.push([Some(1_300.0), None]);
    let drawing: Drawing = draw_once(&lines(1, false, Some(1_100.0)), &history, FRAME);
    assert_eq!(drawing.top, 1_500.0);
    // Numbers of half the size make a whole out of parts that is a hair too large, and that is no reading above it.
    history.push([Some(1_100.05), None]);
    let short: Frame = Frame {
        span: 0,
        ..FRAME
    };
    assert_eq!(
        top_of_the_scale(&lines(1, false, Some(1_100.0)), &history, short.span),
        1_100.0
    );
}

#[test]
fn a_reading_above_the_natural_end_stays_inside() {
    assert_eq!(down(150.0, 100.0, 101.5), HALF_A_LINE);
    assert!(down(f64::NAN, 100.0, 101.5).is_nan());
    // A graph too low for a line still has a place for it.
    assert_eq!(down(50.0, 100.0, 1.0), HALF_A_LINE);
}

#[test]
fn the_pointer_finds_the_closest_moment() {
    let history: History = two_lines();
    assert_eq!(moment_under(&history, 2, 1.0), Some(2));
    assert_eq!(moment_under(&history, 2, 0.6), Some(1));
    assert_eq!(moment_under(&history, 2, 0.0), Some(0));
    // Beside the graph counts as its edge.
    assert_eq!(moment_under(&history, 2, 7.0), Some(2));
    // Before the start of the program there is nothing.
    assert_eq!(moment_under(&history, 300, 0.0), None);
}

/// What:
///     How long all graphs of a computer with 32 threads may take,
///     drawn anew.
/// Why:
///     They are drawn once a second.
///     Measured on 2026-12-25 without optimization on four threads of a shared server:
///     the 100 graphs below took 60 ms,
///     and 3 ms with it.
///     Ten times that leaves room for a busy computer
///     and still fails when the work grows with the square of the lines.
const MOST_TIME: Duration = Duration::from_millis(600);

#[test]
fn all_graphs_of_a_large_computer_are_drawn_in_time() {
    let mut history: History = History::new(3_601);
    for moment in 0..3_600 {
        history.push((0..3).map(|line| return Some(f64::from(moment * 7 % 90 + line))));
    }
    let frame: Frame = Frame {
        width: 380.0,
        height: 80.0,
        span: 300,
    };
    let shown_lines: Shown = lines(3, true, Some(300.0));
    let start: Instant = Instant::now();
    for _ in 0..100 {
        // `black_box` keeps the compiler from leaving out work whose result nobody uses.
        std::hint::black_box(draw_once(&shown_lines, &history, frame));
    }
    let taken: Duration = start.elapsed();
    // `println!` shows the time when the test fails or is run with `--no-capture`.
    println!("100 graphs took {taken:?}");
    assert!(taken < MOST_TIME, "{taken:?}");
}

/// A total is the sum of its parts at each moment,
/// and a part without a reading adds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a total adds its parts up', () => ...);
/// ```
#[test]
fn a_total_adds_its_parts_up() {
    let mut history: History = History::new(10);
    let gone: Option<f64> = None;
    for readings in [[Some(10.0), Some(40.0)], [Some(10.0), gone], [gone, gone]] {
        history.push(readings);
    }
    let shown: Shown = Shown {
        title: String::new(),
        lines: vec![ShownLine {
            parts: vec![
                Part {
                    position: 0,
                    factor: 1.0,
                },
                Part {
                    position: 1,
                    factor: 0.5,
                },
            ],
            name: String::new(),
            about: String::new(),
            is_counted: true,
            limit: None,
        }],
        headline: None,
        unit: Unit::Percent,
        is_stacked: false,
        top: Some(100.0),
    };
    assert_eq!(value_at(&shown, &history, 0, 0), 30.0);
    assert_eq!(value_at(&shown, &history, 0, 1), 10.0);
    assert!(value_at(&shown, &history, 0, 2).is_nan());
}

#[test]
fn the_top_of_the_scale_is_known_before_anything_is_drawn() {
    let mut history: History = History::new(1_000);
    for second in 0..700_u32 {
        // Numbers without an order, with a gap now and then.
        let first: f64 = f64::from(second * 7_919 % 4_001);
        let second_one: Option<f64> = (second % 9 != 0).then_some(first / 3.0);
        history.push([Some(first), second_one]);
    }
    for (stacked, natural) in [(false, None), (true, None), (true, Some(9_000.0))] {
        for span in [2, 60, 300, 900] {
            let shown: Shown = lines(2, stacked, natural);
            let top: f64 = top_of_the_scale(&shown, &history, span);
            for width in [40.0, 333.0, 2_000.0] {
                let frame: Frame = Frame {
                    width,
                    height: 90.0,
                    span,
                };
                assert_eq!(
                    draw_once(&shown, &history, frame).top,
                    top,
                    "{stacked} {span}"
                );
            }
        }
    }
}

/// A person can ask for a long time in one graph,
/// and every graph is drawn anew each second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('drawing a stack grows with the time it shows', () => ...);
/// ```
#[test]
fn drawing_a_stack_grows_with_the_time_it_shows() {
    assert_time_grows_linearly(
        "a stack of three lines over a long time",
        1_000,
        |seconds: usize| {
            let mut history: History = History::new(seconds);
            for moment in 0..seconds {
                history.push((0..3).map(|line| return Some((moment * 7 % 90 + line) as f64)));
            }
            let frame: Frame = Frame {
                width: 380.0,
                height: 80.0,
                span: seconds as u32,
            };
            return (lines(3, true, None), history, frame);
        },
        |(shown, history, frame): &mut (Shown, History, Frame)| {
            // `black_box` keeps the compiler from leaving out work whose result nobody uses.
            std::hint::black_box(draw_once(shown, history, *frame));
        },
    );
}
