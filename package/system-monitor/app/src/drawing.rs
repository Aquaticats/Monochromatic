//! What:
//!     Turns the readings of a graph into outlines of the size it has on the screen.
//! Why:
//!     A stacked line stands on the ones below it,
//!     so all lines of a graph are worked out together
//!     and with the same moments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Drawing = { top: number; lines: { line: string; band: string }[] };
//! export const draw = ({ shown, history, frame }: Args): Drawing => ...;
//! ```

/// Lines with dashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Asked, Dashes, patternOf } from './dashed_outline.ts';
/// ```
use crate::dashed_outline::{
    Asked,
    Dashes,
    pattern_of,
};
/// The past readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type History } from './history.ts';
/// ```
use crate::history::History;
/// Outlines as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bandText, lineText, type Place } from './path_text.ts';
/// ```
use crate::path_text::{
    Place,
    band_text,
    line_text,
};
/// Where a value stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { down } from './scale.ts';
/// ```
use crate::scale::down;
/// The lines of a graph with what they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shown } from './shown_line.ts';
/// ```
use crate::shown_line::Shown;
/// The moments worth a point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { momentsInAGroup, momentsWorthAPoint, type Point } from './thinning.ts';
/// ```
use crate::thinning::{
    Point,
    moments_in_a_group,
    moments_worth_a_point,
};

/// The values of the lines and the end of their scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstMoment, highest, sumAt, topFor, valueAt } from './values_of_a_graph.ts';
/// ```
use crate::values_of_a_graph::{
    first_moment,
    highest,
    sum_at,
    top_for,
    value_at,
};

/// What:
///     How far the lowest band reaches below the zero line,
///     where the window cuts it off.
/// Why:
///     The renderer smooths the edge of a filled area,
///     and in a very narrow valley that smoothing reaches several dots past the area's own points.
///     It forgets the cut for an area whose points all lie inside
///     (`doc/troubleshooting/femtovg-fill-reaches-past-its-clip.md`),
///     so the area has to go past it.
const BELOW_THE_ZERO_LINE: f32 = 2.0;

/// What:
///     The size of the drawing and the time it covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { width: number; height: number; span: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Dots from left to right.
    pub width: f32,
    /// Dots from top to bottom.
    pub height: f32,
    /// Seconds from left to right.
    pub span: u32,
}

/// The two outlines of one line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawnLine {
    /// The line itself.
    pub line: String,
    /// The band down to the line below it,
    /// empty when the lines are not stacked.
    pub band: String,
}

/// A graph ready to be shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// The number at its top.
    pub top: f64,
    /// Its lines,
    /// in the order of the graph.
    pub lines: Vec<DrawnLine>,
}

/// What:
///     Where a moment stands from left to right.
fn across(
    history: &History,
    frame: Frame,
    moment: u64,
) -> f32 {
    let age: u64 = history.moments().saturating_sub(moment + 1);
    return frame.width * (1.0 - age as f32 / frame.span as f32);
}

/// The moments of one line that are worth a point.
fn points_of(
    shown: &Shown,
    history: &History,
    frame: Frame,
    group: u64,
    line: usize,
) -> Vec<Point> {
    let from: u64 = first_moment(history, frame.span);
    let mut values: Vec<f32> = Vec::new();
    for moment in from..history.moments() {
        values.push(value_at(shown, history, line, moment) as f32);
    }
    return moments_worth_a_point(from, group, &values);
}

/// What a graph is drawn from.
#[derive(Clone, Copy)]
struct Source<'a> {
    /// The lines.
    shown: &'a Shown,
    /// The past readings.
    history: &'a History,
    /// The size and the time.
    frame: Frame,
    /// How many moments share one pair of points.
    group: u64,
}

/// What:
///     The outline of one line through some points,
///     with nothing below it.
///     Where lines can cross,
///     all but the first are dashed.
fn outline(
    source: Source,
    line: usize,
    points: &[Point],
    top: f64,
    dashes: &mut Dashes,
) -> DrawnLine {
    let Source {
        shown,
        history,
        frame,
        group,
    } = source;
    if let Some(pattern) = pattern_of(shown, line) {
        let asked: Asked = Asked {
            parts: &shown.lines[line].parts,
            points,
            history,
            group,
            width: frame.width,
            step: f64::from(frame.width) / f64::from(frame.span),
            top,
            height: frame.height,
        };
        return DrawnLine {
            line: dashes.outline(line, pattern, &asked),
            band: String::new(),
        };
    }
    let mut heights: Vec<f64> = Vec::with_capacity(points.len());
    for point in points {
        heights.push(f64::from(point.value));
    }
    return DrawnLine {
        line: line_text(&edge(points, &heights, history, frame, top)),
        band: String::new(),
    };
}

/// Where a line goes that has these heights at the moments of these points.
fn edge(
    points: &[Point],
    heights: &[f64],
    history: &History,
    frame: Frame,
    top: f64,
) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::with_capacity(points.len());
    for (point, height) in points.iter().zip(heights) {
        places.push(Place {
            across: across(history, frame, point.moment),
            down: down(*height, top, frame.height),
        });
    }
    return places;
}

/// The lines beside each other,
/// each with its own moments.
fn draw_lines(
    source: Source,
    dashes: &mut Dashes,
) -> Drawing {
    let Source {
        shown,
        history,
        frame,
        group,
    } = source;
    let mut points: Vec<Vec<Point>> = Vec::with_capacity(shown.lines.len());
    for line in 0..shown.lines.len() {
        points.push(points_of(shown, history, frame, group, line));
    }
    // `flatten` joins the lists of all lines into one.
    let top: f64 = top_for(shown, highest(points.iter().flatten()));
    let mut lines: Vec<DrawnLine> = Vec::with_capacity(points.len());
    for (line, of_the_line) in points.iter().enumerate() {
        lines.push(outline(source, line, of_the_line, top, dashes));
    }
    return Drawing {
        top,
        lines,
    };
}

/// The lines on top of each other,
/// all with the moments that matter for their sum.
fn draw_stacked(
    source: Source,
    dashes: &mut Dashes,
) -> Drawing {
    let Source {
        shown,
        history,
        frame,
        group,
    } = source;
    let count: usize = shown.lines.len();
    let from: u64 = first_moment(history, frame.span);
    let mut whole: Vec<f32> = Vec::new();
    for moment in from..history.moments() {
        whole.push(sum_at(shown, history, count, moment) as f32);
    }
    let points: Vec<Point> = moments_worth_a_point(from, group, &whole);
    let mut largest: f64 = highest(&points);
    for (line, one) in shown.lines.iter().enumerate() {
        if !one.is_counted {
            largest = largest.max(highest(&points_of(shown, history, frame, group, line)));
        }
    }
    let top: f64 = top_for(shown, largest);
    // How high the lines so far stand at each point; a gap stays `NaN` whatever is added to it.
    let mut sums: Vec<f64> = Vec::with_capacity(points.len());
    for point in &points {
        sums.push(if point.value.is_nan() { f64::NAN } else { 0.0 });
    }
    let mut lower: Vec<Place> = edge(&points, &sums, history, frame, top);
    for place in &mut lower {
        place.down += BELOW_THE_ZERO_LINE;
    }
    let mut lines: Vec<DrawnLine> = Vec::with_capacity(count);
    for line in 0..count {
        if !shown.lines[line].is_counted {
            let alone: Vec<Point> = points_of(shown, history, frame, group, line);
            lines.push(outline(source, line, &alone, top, dashes));
            continue;
        }
        for (sum, point) in sums.iter_mut().zip(&points) {
            let value: f64 = value_at(shown, history, line, point.moment);
            if !value.is_nan() {
                *sum += value;
            }
        }
        let upper: Vec<Place> = edge(&points, &sums, history, frame, top);
        lines.push(DrawnLine {
            line: line_text(&upper),
            band: band_text(&upper, &lower),
        });
        lower = upper;
    }
    return Drawing {
        top,
        lines,
    };
}

/// What:
///     The outlines of a graph.
///     `dashes` remembers its dashed lines from one second to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const draw = ({ shown, history, frame, dashes }: Args): Drawing => ...;
/// ```
pub fn draw(
    shown: &Shown,
    history: &History,
    frame: Frame,
    dashes: &mut Dashes,
) -> Drawing {
    let source: Source = Source {
        shown,
        history,
        frame,
        group: moments_in_a_group(u64::from(frame.span), frame.width),
    };
    if shown.is_stacked {
        return draw_stacked(source, dashes);
    }
    return draw_lines(source, dashes);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "drawing_tests.rs"]
mod tests;
