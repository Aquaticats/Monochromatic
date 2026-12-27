//! What:
//!     Which lines of a graph are dashed,
//!     and their outlines.
//! Why:
//!     Lines that can cross are hard to follow by their colour alone,
//!     in print and for a person who sees fewer colours not at all.
//!     A dashed line is laid out as its readings come and kept from second to second,
//!     so its dashes move with it and no peak falls into a gap
//!     (`package/dash-layout/core-rust`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Dashes { outline(line: number, asked: Asked): string | undefined }
//! export const sampleOutline = (pattern: Pattern | undefined, width: number, down: number): string => ...;
//! ```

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
/// import { type Place as PlaceOfText, writeStep } from './path_text.ts';
/// ```
use crate::path_text::{
    Place as PlaceOfText,
    write_step,
};
/// The lines of a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Part, type Shown } from './shown_line.ts';
/// ```
use crate::shown_line::{
    Part,
    Shown,
};
/// The moments worth a point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Point } from './thinning.ts';
/// ```
use crate::thinning::Point;
/// What:
///     This repository's layout for dashes:
///     `DashedLine` takes one point after another,
///     `Pattern` says what the dashes look like,
///     `Pen` what to do at a place and `Place` where that is.
/// Why:
///     Slint's own dashes are counted along a line whatever they hit,
///     and would hide peaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DashedLine, type Pattern, Pen, type Place } from '@monochromatic-dev/dash-layout';
/// ```
use monochromatic_dash_layout::{
    DashedLine,
    Pattern,
    Pen,
    Place,
};

/// What:
///     The kinds of line in the order of a graph's lines,
///     in dots.
///     `None` is a line without gaps.
/// Why:
///     The first lines of a graph get the kinds that are easiest to tell apart:
///     whole,
///     dashes,
///     dots and both.
const PATTERNS: [Option<Pattern>; 8] = [
    None,
    dashes(6.0, 3.0),
    dashes(2.0, 2.5),
    dashes_and_dots(7.0, 2.5),
    dashes(12.0, 3.0),
    dashes(3.5, 3.5),
    dashes_and_dots(13.0, 2.5),
    dashes(2.0, 5.0),
];

/// A line of dashes.
/// A `const fn` can be worked out when the program is built.
const fn dashes(
    ink: f32,
    gap: f32,
) -> Option<Pattern> {
    return Some(Pattern {
        ink,
        gap,
        dot: None,
    });
}

/// A line of dashes with a dot between two of them.
const fn dashes_and_dots(
    ink: f32,
    gap: f32,
) -> Option<Pattern> {
    return Some(Pattern {
        ink,
        gap,
        dot: Some(2.0),
    });
}

/// What:
///     The pattern of a line,
///     or `None` for one without gaps.
///     A single line crosses nothing,
///     and neither do the parts of a stack.
/// Why:
///     The colours repeat after the eighth line.
///     The patterns are one further along then,
///     so no two of the first 64 lines have both in common.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const patternOf = ({ shown, line }: Args): Pattern | undefined => ...;
/// ```
pub fn pattern_of(
    shown: &Shown,
    line: usize,
) -> Option<Pattern> {
    let is_part_of_a_stack: bool = shown.is_stacked && shown.lines.get(line)?.is_counted;
    if shown.lines.len() < 2 || is_part_of_a_stack {
        return None;
    }
    return PATTERNS[(line + line / PATTERNS.len()) % PATTERNS.len()];
}

/// What one line is drawn from.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// The readings the line is made of.
    pub parts: &'a [Part],
    /// The points of the graph,
    /// oldest first.
    pub points: &'a [Point],
    /// The past readings.
    pub history: &'a History,
    /// How many moments share one pair of points.
    pub group: u64,
    /// Dots from left to right.
    pub width: f32,
    /// Dots from one moment to the next.
    pub step: f64,
    /// The number at the top of the scale.
    pub top: f64,
    /// Dots from top to bottom.
    pub height: f32,
}

/// What:
///     A line that is laid out,
///     with everything that decides where its points are.
///     When any of it changes,
///     the line is laid out anew.
#[derive(Clone, Debug)]
struct Kept {
    /// See `Asked`.
    parts: Vec<Part>,
    /// See `Asked`.
    step: f64,
    /// See `Asked`.
    top: f64,
    /// See `Asked`.
    height: f32,
    /// What its dashes look like.
    pattern: Pattern,
    /// The first moment that is not in the line yet.
    next: u64,
    /// The line,
    /// with the start of the program at 0.
    line: DashedLine,
}

/// The methods of a kept line.
impl Kept {
    /// Whether it can go on as it is.
    fn fits(
        &self,
        asked: &Asked,
        pattern: Pattern,
    ) -> bool {
        return self.parts == asked.parts
            && self.step == asked.step
            && self.top == asked.top
            && self.height == asked.height
            && self.pattern == pattern;
    }
}

/// The dashed lines of one graph,
/// by their position.
#[derive(Clone, Debug, Default)]
pub struct Dashes(
    /// The lines.
    Vec<Option<Kept>>,
);

/// The methods of the dashed lines.
impl Dashes {
    /// What:
    ///     The outline of a dashed line as the window reads it.
    ///     `down` tells where a value stands.
    /// Why:
    ///     The points of the newest group can still change:
    ///     a reading that is still to come may be higher.
    ///     They are drawn in ink behind the dashes and laid out once their group is full.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outline(line: number, pattern: Pattern, asked: Asked, down: (value: number) => number): string
    /// ```
    pub fn outline(
        &mut self,
        line: usize,
        pattern: Pattern,
        asked: &Asked,
        down: impl Fn(f64) -> f32,
    ) -> String {
        if self.0.len() <= line {
            // `resize_with` fills new places with what the function gives.
            self.0.resize_with(line + 1, || return None);
        }
        // `take` leaves nothing behind, and `filter` keeps the line only when it still fits.
        let mut kept: Kept = self.0[line]
            .take()
            .filter(|known| return known.fits(asked, pattern))
            .unwrap_or_else(|| {
                return Kept {
                    parts: asked.parts.to_vec(),
                    step: asked.step,
                    top: asked.top,
                    height: asked.height,
                    pattern,
                    next: 0,
                    line: DashedLine::new(pattern),
                };
            });
        let moments: u64 = asked.history.moments();
        let place_of = |point: &Point| -> Place {
            return Place {
                x: point.moment as f64 * asked.step,
                y: down(f64::from(point.value)),
            };
        };
        let left: f64 = moments.saturating_sub(1) as f64 * asked.step - f64::from(asked.width);
        kept.line.forget_before(left);
        // Groups are counted from the start of the program, and this one is not full yet.
        let open: u64 = moments / asked.group * asked.group;
        for point in asked.points {
            if point.moment < kept.next || point.moment >= open {
                continue;
            }
            if point.value.is_nan() {
                kept.line.lift();
            } else {
                kept.line.push(place_of(point));
            }
        }
        kept.next = kept.next.max(open);
        let mut text: String = String::new();
        let mut write = |pen: Pen, place: Place| {
            write_step(
                &mut text,
                match pen {
                    Pen::PutDown => 'M',
                    Pen::DrawTo => 'L',
                },
                PlaceOfText {
                    across: (place.x - left) as f32,
                    down: place.y,
                },
            );
        };
        // Half a tenth of a dot of room, because the first point can lie a hair beside the edge.
        kept.line.draw(left - 0.05, &mut write);
        let mut pen: Pen = Pen::PutDown;
        for point in asked.points {
            let is_laid_out: bool = point.moment < open;
            if point.value.is_nan() {
                pen = Pen::PutDown;
            } else if is_laid_out {
                pen = Pen::DrawTo;
            } else {
                write(pen, place_of(point));
                pen = Pen::DrawTo;
            }
        }
        self.0[line] = Some(kept);
        return text;
    }
}

/// What:
///     A short piece of a line for the place beside its name,
///     or empty text for a line without gaps,
///     which the window draws itself.
///     It starts with ink,
///     and `down` is where it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sampleOutline = (pattern: Pattern | undefined, width: number, down: number): string => ...;
/// ```
pub fn sample_outline(
    pattern: Option<Pattern>,
    width: f32,
    down: f32,
) -> String {
    let mut text: String = String::new();
    let Some(known) = pattern else {
        return text;
    };
    let marks: Vec<f32> = match known.dot {
        Some(dot) => vec![known.ink, dot],
        None => vec![known.ink],
    };
    let mut across: f32 = 0.0;
    // `cycle` starts over at the end of the list, and `take_while` could not see `across` change.
    for mark in marks.into_iter().cycle() {
        if across >= width {
            break;
        }
        let end: f32 = (across + mark).min(width);
        for (letter, place) in [('M', across), ('L', end)] {
            write_step(
                &mut text,
                letter,
                PlaceOfText {
                    across: place,
                    down,
                },
            );
        }
        across = end + known.gap;
    }
    return text;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "dashed_outline_tests.rs"]
mod tests;
