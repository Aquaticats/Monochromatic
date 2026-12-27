//! What:
//!     A dashed line that grows on the right and is let go of on the left.
//! Why:
//!     A graph gets one reading a second and may run for days.
//!     What is laid out once stays laid out,
//!     so a new reading costs the same however long the line is,
//!     and the dashes move with the line and never flicker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class DashedLine {
//!   push(place: Place): void; lift(): void; forgetBefore(x: number): void;
//!   strokes(left: number): [Pen, Place][];
//! }
//! ```

/// Stretches and gaps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fit, type Gap, lay, type Point, type Stretch } from './a_stretch.ts';
/// ```
use crate::a_stretch::{
    Fit,
    Gap,
    Point,
    Stretch,
    lay,
};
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
///     Points come on the right and go on the left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An array with `push` and a `shift` that does not move the rest.
/// ```
use std::collections::VecDeque;
/// What:
///     `Range` is a stretch of numbers from one up to another,
///     written `from..to`,
///     without the last one.
/// Why:
///     The pen goes through the points between two gaps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number };
/// ```
use std::ops::Range;

/// What:
///     A line that turns by fewer dots than this wobbles and has no peak there.
/// Why:
///     It is twice the thickness of the lines this was made for.
///     Between two smaller turns not even the shortest gap has room.
pub const TURN: f32 = 3.0;

/// After so many repetitions without a turn a stretch ends all the same.
/// It bounds what a new point can cost on a line that stays level.
const LONGEST: f64 = 6.0;

/// What to do with the pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pen {
    /// Put it down at a place without drawing.
    PutDown,
    /// Draw from where it is to a place.
    DrawTo,
}

/// Which way a line goes since its last turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// It has not gone far enough to tell.
    Unknown,
    /// Down the screen,
    /// where `y` grows.
    Down,
    /// Up the screen.
    Up,
}

/// What:
///     The point that has gone furthest one way since the last turn.
/// Why:
///     Its height is kept beside its number,
///     because the point itself can have left the graph by the time the line turns.
#[derive(Clone, Copy, Debug)]
struct Furthest {
    /// The number of the point.
    number: u64,
    /// How far from the top it is.
    y: f32,
}

/// What:
///     Moves the pen to a place,
///     with ink unless the line begins there.
///     What is on the left of `left` is not drawn.
fn go_to(
    place: Place,
    begins: bool,
    left: f64,
    strokes: &mut Vec<(Pen, Place)>,
) {
    if place.x < left {
        return;
    }
    let pen: Pen = if begins || strokes.is_empty() {
        Pen::PutDown
    } else {
        Pen::DrawTo
    };
    strokes.push((pen, place));
}

/// A dashed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DashedLine { #points: Point[] = []; #gaps: Gap[] = []; ... }
/// ```
#[derive(Clone, Debug)]
pub struct DashedLine {
    /// What its dashes look like.
    pattern: Pattern,
    /// The points it still has.
    points: VecDeque<Point>,
    /// The number of the first of them.
    /// Points keep their number for as long as the line lives.
    first: u64,
    /// The gaps of every finished stretch.
    gaps: VecDeque<Gap>,
    /// The number of the point where the present stretch starts,
    /// which is a turn or a place where a level line was cut.
    start: u64,
    /// Which way the line goes.
    way: Way,
    /// The highest point on the screen since the last turn.
    highest: Furthest,
    /// The lowest one.
    lowest: Furthest,
    /// Whether the next point begins the line anew.
    is_lifted: bool,
}

/// The methods of a dashed line.
impl DashedLine {
    /// A line without points.
    pub fn new(pattern: Pattern) -> Self {
        let nowhere: Furthest = Furthest {
            number: 0,
            y: 0.0,
        };
        return Self {
            pattern,
            points: VecDeque::new(),
            first: 0,
            gaps: VecDeque::new(),
            start: 0,
            way: Way::Unknown,
            highest: nowhere,
            lowest: nowhere,
            is_lifted: true,
        };
    }

    /// The point with this number.
    fn point(
        &self,
        number: u64,
    ) -> Point {
        return self.points[(number - self.first) as usize];
    }

    /// The number of the newest point.
    /// There has to be one.
    fn newest(&self) -> u64 {
        return self.first + self.points.len() as u64 - 1;
    }

    /// The newest point with its height.
    fn newest_height(&self) -> Furthest {
        let number: u64 = self.newest();
        return Furthest {
            number,
            y: self.point(number).place.y,
        };
    }

    /// Ends the present stretch at a point and lays it out for good.
    fn finish(
        &mut self,
        end: u64,
    ) {
        lay(
            Stretch {
                points: &self.points,
                first: self.first,
                start: self.start,
                end,
            },
            self.pattern,
            Fit::Whole,
            &mut self.gaps,
        );
        self.start = end.max(self.start);
    }

    /// What:
    ///     Finds out whether the line has turned,
    ///     and ends the stretch at the turn when it has.
    fn look_for_a_turn(&mut self) {
        let newest: Furthest = self.newest_height();
        // On its way down only the lowest point matters.
        if self.way != Way::Down && newest.y < self.highest.y {
            self.highest = newest;
        }
        if self.way != Way::Up && newest.y > self.lowest.y {
            self.lowest = newest;
        }
        if self.way != Way::Down && newest.y - self.highest.y >= TURN {
            self.finish(self.highest.number);
            self.way = Way::Down;
            self.lowest = newest;
        } else if self.way != Way::Up && self.lowest.y - newest.y >= TURN {
            self.finish(self.lowest.number);
            self.way = Way::Up;
            self.highest = newest;
        }
    }

    /// What:
    ///     The point that becomes the next turn if the line turns now,
    ///     or the start of the stretch when no way is known.
    fn possible_turn(&self) -> u64 {
        return match self.way {
            Way::Unknown => self.start,
            Way::Down => self.lowest.number.max(self.start),
            Way::Up => self.highest.number.max(self.start),
        };
    }

    /// What:
    ///     Adds a point behind the others.
    ///     It costs the same however many there are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line.push({ x: 12, y: 40 });
    /// ```
    pub fn push(
        &mut self,
        place: Place,
    ) {
        // `back` lends the last point, and `copied` makes a copy of it.
        let last: Option<Point> = self.points.back().copied();
        let along: f64 = match last {
            Some(before) => {
                let across: f64 = place.x - before.place.x;
                let down: f64 = f64::from(place.y - before.place.y);
                before.along + (across * across + down * down).sqrt()
            }
            None => 0.0,
        };
        self.points.push_back(Point {
            place,
            along,
            begins: self.is_lifted,
        });
        let newest: u64 = self.newest();
        if self.is_lifted {
            self.is_lifted = false;
            self.start = newest;
            self.way = Way::Unknown;
            self.highest = self.newest_height();
            self.lowest = self.highest;
            return;
        }
        self.look_for_a_turn();
        if along - self.point(self.start).along <= LONGEST * self.pattern.whole() {
            return;
        }
        let turn: u64 = self.possible_turn();
        if turn > self.start {
            // The turn may still come, and then it is ink already.
            self.finish(turn);
        } else {
            // The line is level. Which way it came stays known, because a turn is measured from there.
            self.finish(newest);
        }
    }

    /// What:
    ///     Ends the line where it is.
    ///     The next point begins it anew,
    ///     and nothing is drawn between the two.
    pub fn lift(&mut self) {
        if self.is_lifted {
            return;
        }
        let newest: u64 = self.newest();
        let turn: u64 = self.possible_turn();
        self.finish(turn);
        self.finish(newest);
        self.is_lifted = true;
    }

    /// What:
    ///     Lets go of points and gaps on the left of `x`.
    ///     The point in front of `x` and those of the present stretch stay.
    pub fn forget_before(
        &mut self,
        x: f64,
    ) {
        // `front` lends the first gap, and `None` ends the loop.
        while let Some(gap) = self.gaps.front()
            && gap.to.x < x
        {
            self.gaps.pop_front();
        }
        while self.first < self.start
            && let Some(second) = self.points.get(1)
            && second.place.x < x
        {
            self.points.pop_front();
            self.first += 1;
        }
    }

    /// What:
    ///     Every gap from left to right.
    ///     `impl Iterator` is something a `for` loop can walk through.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// *everyGap(): Generator<Gap>
    /// ```
    pub fn every_gap(&self) -> impl Iterator<Item = Gap> {
        let mut growing: Vec<Gap> = Vec::new();
        if !self.is_lifted {
            // The stretch that still grows: what may become a turn is ink already.
            let turn: u64 = self.possible_turn();
            for (start, end, fit) in [
                (self.start, turn, Fit::Whole),
                (turn, self.newest(), Fit::Usual),
            ] {
                lay(
                    Stretch {
                        points: &self.points,
                        first: self.first,
                        start,
                        end,
                    },
                    self.pattern,
                    fit,
                    &mut growing,
                );
            }
        }
        // `copied` hands out copies, and `chain` goes on with the second list after the first.
        return self.gaps.iter().copied().chain(growing);
    }

    /// What:
    ///     What a pen has to do to draw everything on the right of `left`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const [pen, { x, y }] of line.strokes(0)) pen === 'putDown' ? path.moveTo(x, y) : path.lineTo(x, y);
    /// ```
    pub fn strokes(
        &self,
        left: f64,
    ) -> Vec<(Pen, Place)> {
        let mut strokes: Vec<(Pen, Place)> =
            Vec::with_capacity(self.points.len() + 2 * self.gaps.len());
        let mut next: u64 = self.first;
        for gap in self.every_gap() {
            self.go_through(next..gap.after + 1, left, &mut strokes);
            go_to(gap.from, false, left, &mut strokes);
            go_to(gap.to, true, left, &mut strokes);
            next = gap.before;
        }
        let end: u64 = self.first + self.points.len() as u64;
        self.go_through(next..end, left, &mut strokes);
        return strokes;
    }

    /// Moves the pen through the points with these numbers.
    fn go_through(
        &self,
        numbers: Range<u64>,
        left: f64,
        strokes: &mut Vec<(Pen, Place)>,
    ) {
        for number in numbers {
            let point: Point = self.point(number);
            go_to(point.place, point.begins, left, strokes);
        }
    }
}
