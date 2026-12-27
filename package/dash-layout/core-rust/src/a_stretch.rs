//! What:
//!     Lays the gaps of one stretch of a line,
//!     from one turn of the line to the next.
//! Why:
//!     A row of justified text fits whole words between two edges.
//!     A stretch fits whole repetitions between two turns in the same way,
//!     so both turns are ink.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const lay = ({ stretch, pattern, fit, gaps }: Args): void => ...;
//! ```

/// Points and patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Pattern, type Place } from './place_and_pattern.ts';
/// ```
use crate::place_and_pattern::{
    Pattern,
    Place,
};
/// What:
///     `VecDeque` is a list that is cheap to add to at its end and to take from at its start.
/// Why:
///     A graph adds a point on the right and lets one go on the left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An array with `push` and a `shift` that does not move the rest.
/// ```
use std::collections::VecDeque;

/// A point with how far along the line it is.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Where it is.
    pub place: Place,
    /// How long the line is from its first point to this one.
    /// It is measured once,
    /// when the point comes.
    pub along: f64,
    /// Whether the line begins anew here,
    /// after readings that are missing.
    pub begins: bool,
}

/// What:
///     A gap in the ink.
///     `after` and `before` are the numbers of the points around it,
///     counted from the first point the line ever had.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    /// Where the ink ends.
    pub from: Place,
    /// The last point in front of the gap.
    pub after: u64,
    /// Where the ink goes on.
    pub to: Place,
    /// The first point behind the gap.
    pub before: u64,
}

/// How repetitions fill a stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// A whole number of them from end to end.
    Whole,
    /// In their usual length,
    /// with ink where the last one does not fit.
    /// The end of a line that still grows is laid like this,
    /// so its dashes do not move with every new point.
    Usual,
}

/// Points and the two between which a stretch runs.
#[derive(Clone, Copy, Debug)]
pub struct Stretch<'a> {
    /// The kept points of the line.
    pub points: &'a VecDeque<Point>,
    /// The number of the first kept point.
    pub first: u64,
    /// The number of the point where the stretch starts.
    pub start: u64,
    /// The number of the point where it ends.
    pub end: u64,
}

/// What:
///     Walks along a stretch and finds the place at a distance.
///     Distances only get longer,
///     so each step of the line is passed once.
struct Walker<'a> {
    /// The stretch.
    stretch: Stretch<'a>,
    /// The number of the point in front of the present step.
    at: u64,
    /// The two points of the step.
    from: Point,
    /// See `from`.
    to: Point,
}

/// The methods of a stretch.
impl Stretch<'_> {
    /// The point with this number.
    fn point(
        &self,
        number: u64,
    ) -> Point {
        return self.points[(number - self.first) as usize];
    }
}

/// The methods of the walker.
impl Walker<'_> {
    /// The place at a distance from the first point of the line,
    /// and the number of the point in front of it.
    fn walk_to(
        &mut self,
        along: f64,
    ) -> (Place, u64) {
        while self.to.along <= along && self.at + 1 < self.stretch.end {
            self.at += 1;
            self.from = self.to;
            self.to = self.stretch.point(self.at + 1);
        }
        let step: f64 = self.to.along - self.from.along;
        let share: f64 = if step > 0.0 {
            (along - self.from.along) / step
        } else {
            0.0
        };
        let (from, to) = (self.from.place, self.to.place);
        let place: Place = Place {
            x: from.x + (to.x - from.x) * share,
            y: from.y + (to.y - from.y) * share as f32,
        };
        return (place, self.at);
    }
}

/// What:
///     How many repetitions a stretch gets,
///     how long each is,
///     and whether they have the short mark.
///     No repetition means a stretch without a gap.
struct Plan {
    /// How many.
    count: u64,
    /// The length of one.
    each: f64,
    /// What is between the ink of two.
    between: f64,
    /// The short mark.
    dot: Option<f32>,
}

/// Decides how to fill a stretch of this length.
fn plan(
    pattern: Pattern,
    length: f64,
    fit: Fit,
) -> Plan {
    let between: f64 = pattern.between();
    let usual: Plan = Plan {
        count: (length / pattern.whole()).floor() as u64,
        each: pattern.whole(),
        between,
        dot: pattern.dot,
    };
    if fit == Fit::Usual {
        return usual;
    }
    let least: f64 = pattern.least_ink();
    let mut count: f64 = (length / pattern.whole()).round().max(1.0);
    if length / count < least + between {
        count -= 1.0;
    }
    if count >= 1.0 {
        return Plan {
            count: count as u64,
            each: length / count,
            ..usual
        };
    }
    // Too short for a repetition: one gap halfway, or none where it would come close to a turn.
    let gap: f64 = f64::from(pattern.gap);
    return Plan {
        count: u64::from(length >= least + gap + least),
        each: length,
        between: gap,
        dot: None,
    };
}

/// What:
///     Adds every gap of a stretch to a list,
///     from left to right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lay = ({ stretch, pattern, fit, gaps }: { stretch: Stretch; pattern: Pattern; fit: Fit; gaps: Gap[] }): void => ...;
/// ```
pub fn lay(
    stretch: Stretch,
    pattern: Pattern,
    fit: Fit,
    // `impl Extend` takes any kind of list that can grow.
    gaps: &mut impl Extend<Gap>,
) {
    if stretch.end <= stretch.start {
        return;
    }
    let start: f64 = stretch.point(stretch.start).along;
    let length: f64 = stretch.point(stretch.end).along - start;
    let plan: Plan = plan(pattern, length, fit);
    let gap: f64 = f64::from(pattern.gap);
    let mut walker: Walker = Walker {
        stretch,
        at: stretch.start,
        from: stretch.point(stretch.start),
        to: stretch.point(stretch.start + 1),
    };
    let (gaps_in_each, dot): (u8, f64) = match plan.dot {
        Some(length_of_the_mark) => (2, f64::from(length_of_the_mark)),
        None => (1, 0.0),
    };
    for number in 0..plan.count {
        // Half of the ink stands on each side, so a turn is in the middle of its ink.
        let mut along: f64 = start + number as f64 * plan.each + (plan.each - plan.between) / 2.0;
        for _ in 0..gaps_in_each {
            let (from, after) = walker.walk_to(along);
            let (to, last) = walker.walk_to(along + gap);
            gaps.extend([Gap {
                from,
                after,
                to,
                before: last + 1,
            }]);
            along += gap + dot;
        }
    }
}
