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
//!   draw(left: number, pen: (move: Pen, place: Place) => void): void;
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
        // The gaps are lent on their own, so the points can be read at the same time.
        let gaps: &mut VecDeque<Gap> = &mut self.gaps;
        lay(
            Stretch {
                points: &self.points,
                first: self.first,
                start: self.start,
                end,
            },
            self.pattern,
            Fit::Whole,
            |gap| gaps.push_back(gap),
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
        while self.gaps.front().is_some_and(|gap| return gap.to.x < x) {
            self.gaps.pop_front();
        }
        while self.first < self.start
            && self.points.get(1).is_some_and(|point| return point.place.x < x)
        {
            self.points.pop_front();
            self.first += 1;
        }
    }

    /// Hands out every gap from left to right.
    pub fn each_gap(
        &self,
        mut give: impl FnMut(Gap),
    ) {
        for gap in &self.gaps {
            give(*gap);
        }
        if self.is_lifted {
            return;
        }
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
                &mut give,
            );
        }
    }

    /// What:
    ///     Tells a pen how to draw what is on the right of `left`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// line.draw(0, (move, { x, y }) => move === 'putDown' ? path.moveTo(x, y) : path.lineTo(x, y));
    /// ```
    pub fn draw(
        &self,
        left: f64,
        mut pen: impl FnMut(Pen, Place),
    ) {
        let mut is_down: bool = false;
        let mut draw_to = |place: Place, begins: bool| {
            if place.x < left {
                return;
            }
            pen(
                if is_down && !begins {
                    Pen::DrawTo
                } else {
                    Pen::PutDown
                },
                place,
            );
            is_down = true;
        };
        let mut next: u64 = self.first;
        self.each_gap(|gap| {
            while next <= gap.after {
                let point: Point = self.point(next);
                draw_to(point.place, point.begins);
                next += 1;
            }
            draw_to(gap.from, false);
            draw_to(gap.to, true);
            next = gap.before;
        });
        let end: u64 = self.first + self.points.len() as u64;
        while next < end {
            let point: Point = self.point(next);
            draw_to(point.place, point.begins);
            next += 1;
        }
    }
}
