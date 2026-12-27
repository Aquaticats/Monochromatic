//! What:
//!     Draws many made-up lines with every kind of dash
//!     and looks for peaks and valleys in the gaps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('DashedLine', () => { ... });
//! ```

/// The line under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DashedLine, type Gap, type Pattern, Pen, type Place, TURN } from '@monochromatic-dev/dash-layout';
/// ```
use monochromatic_dash_layout::{
    DashedLine,
    Gap,
    Pattern,
    Pen,
    Place,
    TURN,
};

/// Dashes,
/// dots and both.
const PATTERNS: [Pattern; 3] = [
    Pattern {
        ink: 6.0,
        gap: 3.0,
        dot: None,
    },
    Pattern {
        ink: 2.0,
        gap: 2.5,
        dot: None,
    },
    Pattern {
        ink: 7.0,
        gap: 2.5,
        dot: Some(2.0),
    },
];

/// What:
///     Numbers from 0 to 1 that look like chance and are the same in every run.
///     Each is made of the one before it
///     (a "linear congruential generator" with the numbers of the C standard's example).
struct Chance(
    /// The last number.
    u32,
);

/// The methods of the made-up numbers.
impl Chance {
    /// The next one.
    /// `wrapping` lets a number that gets too large start over.
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        // The upper bits look more like chance than the lower ones.
        return (self.0 >> 16) as f32 / 65_536.0;
    }
}

/// What:
///     Lines of three kinds:
///     noise,
///     a level line with sharp peaks,
///     and a slow wave that wobbles.
fn lines() -> Vec<Vec<Place>> {
    let mut all: Vec<Vec<Place>> = Vec::new();
    for seed in 1..=40 {
        let mut chance: Chance = Chance(seed);
        let height: f32 = 20.0 + 100.0 * chance.next();
        let step: f64 = 0.5 + 4.0 * f64::from(chance.next());
        let mut line: Vec<Place> = Vec::new();
        for number in 0..400 {
            let one: f32 = chance.next();
            let share: f32 = match seed % 3 {
                0 => one,
                1 if one > 0.93 => chance.next(),
                1 => 0.02,
                _ => 0.5 + 0.4 * (number as f32 / 20.0).sin() + 0.03 * one,
            };
            line.push(Place {
                x: f64::from(number) * step,
                y: height * (1.0 - share),
            });
        }
        all.push(line);
    }
    return all;
}

/// What:
///     Whether a point is a turn of at least `TURN` dots,
///     found by walking away from it to both sides.
///     It shares no code with the layout.
fn is_turn(
    line: &[Place],
    at: usize,
) -> bool {
    for sign in [1.0, -1.0] {
        let far = |place: &Place| -> f32 { return sign * (line[at].y - place.y) };
        // The first point that is as high or higher ends the search.
        let falls_away = |points: &mut dyn Iterator<Item = &Place>| -> bool {
            for place in points {
                if far(place) <= 0.0 {
                    return false;
                }
                if far(place) >= TURN {
                    return true;
                }
            }
            return false;
        };
        if falls_away(&mut line[..at].iter().rev()) && falls_away(&mut line[at + 1..].iter()) {
            return true;
        }
    }
    return false;
}

/// Every gap of a line.
fn gaps_of(line: &DashedLine) -> Vec<Gap> {
    let mut gaps: Vec<Gap> = Vec::new();
    line.each_gap(|gap| gaps.push(gap));
    return gaps;
}

/// No gap has a turn in it,
/// at whatever point the line has arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no turn is in a gap', () => ...);
/// ```
#[test]
fn no_turn_is_in_a_gap() {
    let mut turns: usize = 0;
    let mut gaps: usize = 0;
    for line in lines() {
        for pattern in PATTERNS {
            let mut dashed: DashedLine = DashedLine::new(pattern);
            for (number, place) in line.iter().enumerate() {
                dashed.push(*place);
                // Looking at every length would take long; every 37th is one of each kind.
                if number % 37 != 0 && number + 1 != line.len() {
                    continue;
                }
                for gap in gaps_of(&dashed) {
                    gaps += 1;
                    for at in gap.after + 1..gap.before {
                        assert!(!is_turn(&line[..=number], at as usize), "{gap:?}");
                    }
                }
            }
            turns += (0..line.len()).filter(|at| return is_turn(&line, *at)).count();
        }
    }
    // The test proves nothing about lines without turns or without gaps.
    assert!(turns > 10_000 && gaps > 10_000, "{turns} turns, {gaps} gaps");
}

/// A gap in front of the last turn stays where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('finished gaps never move', () => ...);
/// ```
#[test]
fn finished_gaps_never_move() {
    for line in lines() {
        for pattern in PATTERNS {
            let mut dashed: DashedLine = DashedLine::new(pattern);
            let mut before: Vec<Gap> = Vec::new();
            for (number, place) in line.iter().enumerate() {
                dashed.push(*place);
                let now: Vec<Gap> = gaps_of(&dashed);
                // What was in front of the last turn is finished.
                let turn: usize = (0..number)
                    .rev()
                    .find(|at| return is_turn(&line[..=number], *at))
                    .unwrap_or(0);
                let finished: Vec<Gap> = before
                    .iter()
                    .filter(|gap| return gap.before <= turn as u64)
                    .copied()
                    .collect();
                assert_eq!(finished, now[..finished.len()]);
                before = now;
            }
        }
    }
}

/// Every gap is as long as the pattern says,
/// measured along the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('gaps keep their length', () => ...);
/// ```
#[test]
fn gaps_keep_their_length() {
    let level: Vec<Place> = (0..200)
        .map(|number| {
            return Place {
                x: f64::from(number) * 2.0,
                y: 10.0,
            };
        })
        .collect();
    for pattern in PATTERNS {
        let mut dashed: DashedLine = DashedLine::new(pattern);
        for place in &level {
            dashed.push(*place);
        }
        let gaps: Vec<Gap> = gaps_of(&dashed);
        assert!(gaps.len() > 20);
        for gap in gaps {
            assert!((gap.to.x - gap.from.x - f64::from(pattern.gap)).abs() < 1e-6);
        }
    }
}

/// Between two points with missing readings nothing is drawn,
/// and the points at both ends are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a lifted line begins anew', () => ...);
/// ```
#[test]
fn a_lifted_line_begins_anew() {
    let mut dashed: DashedLine = DashedLine::new(PATTERNS[0]);
    let at = |x: f64| -> Place { return Place { x, y: 5.0 } };
    for x in 0..30 {
        dashed.push(at(f64::from(x)));
    }
    dashed.lift();
    // Lifting it again changes nothing.
    dashed.lift();
    dashed.push(at(50.0));
    dashed.push(at(51.0));
    let mut moves: Vec<(Pen, f64)> = Vec::new();
    dashed.draw(0.0, |pen, place| moves.push((pen, place.x)));
    let behind: Vec<&(Pen, f64)> = moves.iter().filter(|(_, x)| return *x >= 29.0).collect();
    assert_eq!(
        behind,
        [
            &(Pen::DrawTo, 29.0),
            &(Pen::PutDown, 50.0),
            &(Pen::DrawTo, 51.0)
        ]
    );
}

/// What has left on the left is let go of,
/// and the rest is drawn as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('letting go changes nothing that is still seen', () => ...);
/// ```
#[test]
fn letting_go_changes_nothing_that_is_still_seen() {
    const SEEN: f64 = 100.0;
    for line in lines() {
        for pattern in PATTERNS {
            let mut whole: DashedLine = DashedLine::new(pattern);
            let mut short: DashedLine = DashedLine::new(pattern);
            for place in &line {
                whole.push(*place);
                short.push(*place);
                short.forget_before(place.x - SEEN);
            }
            let left: f64 = line[line.len() - 1].x - SEEN;
            let drawn = |dashed: &DashedLine| -> Vec<(Pen, Place)> {
                let mut moves: Vec<(Pen, Place)> = Vec::new();
                dashed.draw(left, |pen, place| moves.push((pen, place)));
                return moves;
            };
            assert_eq!(drawn(&short), drawn(&whole));
        }
    }
}

/// A line without points draws nothing,
/// and one with a single point only puts the pen down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('short lines are no trouble', () => ...);
/// ```
#[test]
fn short_lines_are_no_trouble() {
    let mut dashed: DashedLine = DashedLine::new(PATTERNS[2]);
    let count = |line: &DashedLine| -> usize {
        let mut moves: usize = 0;
        line.draw(0.0, |_pen, _place| moves += 1);
        return moves;
    };
    dashed.lift();
    dashed.forget_before(9.0);
    assert_eq!((count(&dashed), gaps_of(&dashed).len()), (0, 0));
    dashed.push(Place::default());
    assert_eq!((count(&dashed), gaps_of(&dashed).len()), (1, 0));
}
