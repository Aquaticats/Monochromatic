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
/// The top of a scale without a natural end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { roundTop } from './scale.ts';
/// ```
use crate::scale::round_top;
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

/// How far a line stays away from the top and the bottom,
/// half its own thickness,
/// so that it is not cut in half there.
const HALF_A_LINE: f32 = 0.75;

/// What:
///     The value of one line at a moment as the graph shows it.
///     A part without a reading adds nothing to a total,
///     and `NaN` means that no part has one.
pub fn value_at(
    shown: &Shown,
    history: &History,
    line: usize,
    moment: u64,
) -> f64 {
    let mut sum: f64 = f64::NAN;
    for part in &shown.lines[line].parts {
        let value: f64 = f64::from(history.at(part.position, moment)) * part.factor;
        if value.is_nan() {
            continue;
        }
        sum = if sum.is_nan() { value } else { sum + value };
    }
    return sum;
}

/// What:
///     How high the first `count` lines stand on top of each other at a moment.
///     A line without a reading adds nothing,
///     and neither does one that is no part of the sum.
///     `NaN` means that no part has a reading.
pub fn sum_at(
    shown: &Shown,
    history: &History,
    count: usize,
    moment: u64,
) -> f64 {
    let mut sum: f64 = 0.0;
    let mut has_a_reading: bool = false;
    for line in 0..shown.lines.len() {
        let value: f64 = value_at(shown, history, line, moment);
        if value.is_nan() || !shown.lines[line].is_counted {
            continue;
        }
        has_a_reading = true;
        if line < count {
            sum += value;
        }
    }
    return if has_a_reading { sum } else { f64::NAN };
}

/// What:
///     Where a value stands in the drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const down = ({ value, top, height }: Args): number => ...;
/// ```
pub fn down(
    value: f64,
    top: f64,
    height: f32,
) -> f32 {
    let room: f32 = (height - 2.0 * HALF_A_LINE).max(0.0);
    // `clamp` keeps a reading above the natural end inside the drawing; `NaN` stays `NaN`.
    return HALF_A_LINE + room * (1.0 - (value / top).clamp(0.0, 1.0) as f32);
}

/// What:
///     The first moment of the drawing.
///     The newest one is at the right edge and the span ends at the left one,
///     also while the program has not run that long.
fn first_moment(
    history: &History,
    span: u32,
) -> u64 {
    return history.moments().saturating_sub(u64::from(span) + 1);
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

/// What:
///     The moment closest to a place from left to right,
///     or `None` when nothing was read yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const momentUnder = ({ history, span, share }: Args): number | undefined => ...;
/// ```
pub fn moment_under(
    history: &History,
    span: u32,
    share: f32,
) -> Option<u64> {
    let age: u64 = ((1.0 - share.clamp(0.0, 1.0)) * span as f32).round() as u64;
    return history.moments().checked_sub(age + 1);
}

/// What:
///     The highest of some points,
///     or 0 when there are none.
fn highest<'a>(points: impl IntoIterator<Item = &'a Point>) -> f64 {
    let mut largest: f32 = 0.0;
    for point in points {
        // `f32::max` leaves out `NaN`.
        largest = largest.max(point.value);
    }
    return f64::from(largest);
}

/// What:
///     The number at the top of the scale for a highest reading.
///     It is the natural end where there is one,
///     and a round number above the reading everywhere else,
///     also where a reading is above the natural end.
/// Why:
///     A processor can get hotter than it should,
///     and that must not look like a processor that is just at its limit.
fn top_for(
    shown: &Shown,
    highest_reading: f64,
) -> f64 {
    /// Parts of a whole can add up to a hair more than the whole,
    /// because the readings are kept in numbers of half the size.
    const ROUNDING: f64 = 1.000_1;
    return match shown.top {
        Some(natural) if highest_reading <= natural * ROUNDING => natural,
        _ => round_top(shown.unit, highest_reading),
    };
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
            line: dashes.outline(line, pattern, &asked, |value| {
                return down(value, top, frame.height);
            }),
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
///     The number at the top of the scale without drawing anything.
///     It is the same one that a drawing of any width has.
/// Why:
///     How much room the scale needs decides how wide the drawing is,
///     so this has to be known first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const topOfTheScale = ({ shown, history, span }: Args): number => ...;
/// ```
pub fn top_of_the_scale(
    shown: &Shown,
    history: &History,
    span: u32,
) -> f64 {
    let mut largest: f32 = 0.0;
    for moment in first_moment(history, span)..history.moments() {
        if shown.is_stacked {
            // `f32::max` leaves out `NaN`.
            largest = largest.max(sum_at(shown, history, shown.lines.len(), moment) as f32);
        }
        for (line, one) in shown.lines.iter().enumerate() {
            if !shown.is_stacked || !one.is_counted {
                largest = largest.max(value_at(shown, history, line, moment) as f32);
            }
        }
    }
    return top_for(shown, f64::from(largest));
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
