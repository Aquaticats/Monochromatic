//! What:
//!     Chooses which moments of a long time are worth a point of the line.
//! Why:
//!     An hour has 3,600 readings and a small graph has 200 dots across.
//!     More points than dots cost time and change nothing a person can see:
//!     on the test machine,
//!     8 graphs of 3,600 points took 46 ms to draw and 300 points took 6.5 ms.
//!     Averages would hide short peaks,
//!     which are what a person looks for,
//!     so each group of moments gives its lowest and its highest one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const momentsWorthAPoint = ({ from, to, group, valueAt }: Args): Point[] => ...;
//! ```

/// How many dots of the screen one point of a line stands for.
const DOTS_FOR_A_POINT: f32 = 2.0;

/// How many points one group of moments gives:
/// its lowest and its highest.
const POINTS_OF_A_GROUP: f32 = 2.0;

/// What:
///     How many moments share one pair of points.
///     1 means that every moment gets a point of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const momentsInAGroup = ({ span, width }: { span: number; width: number }): number => ...;
/// ```
pub fn moments_in_a_group(
    span: u64,
    width: f32,
) -> u64 {
    let points: f32 = (width / DOTS_FOR_A_POINT).max(1.0);
    if span as f32 <= points {
        return 1;
    }
    // `ceil` rounds up, so there are never more points than wanted.
    return (span as f32 * POINTS_OF_A_GROUP / points).ceil() as u64;
}

/// What:
///     One moment that gets a point,
///     and its value there.
///     A value of `NaN` is a gap in the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Point = { moment: number; value: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The number of the moment.
    pub moment: u64,
    /// The value.
    pub value: f32,
}

/// What:
///     The moments that get a point,
///     in the order of time.
///     `values` has the value of the moment `from` and of each one after it.
///     Groups start at multiples of their size,
///     counted from the start of the program.
/// Why:
///     Groups that started at the left edge would pick other moments each second,
///     and an old peak would flicker while it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const momentsWorthAPoint = ({ from, group, values }: {
///   from: number; group: number; values: number[];
/// }): Point[] => ...;
/// ```
pub fn moments_worth_a_point(
    from: u64,
    group: u64,
    values: &[f32],
) -> Vec<Point> {
    let to: u64 = from + values.len() as u64;
    let mut points: Vec<Point> = Vec::new();
    let mut start: u64 = from;
    while start < to {
        let end: u64 = ((start / group + 1) * group).min(to);
        let mut lowest: Option<Point> = None;
        let mut highest: Option<Point> = None;
        for moment in start..end {
            let value: f32 = values[(moment - from) as usize];
            if value.is_nan() {
                continue;
            }
            let point: Point = Point {
                moment,
                value,
            };
            // `matches!` with an `if` is true only for a value that also meets the condition.
            if !matches!(lowest, Some(known) if known.value <= value) {
                lowest = Some(point);
            }
            if !matches!(highest, Some(known) if known.value >= value) {
                highest = Some(point);
            }
        }
        match (lowest, highest) {
            (Some(low), Some(high)) => {
                let (first, second) = if low.moment <= high.moment {
                    (low, high)
                } else {
                    (high, low)
                };
                points.push(first);
                if second.moment != first.moment {
                    points.push(second);
                }
            }
            _ => {
                points.push(Point {
                    moment: start,
                    value: f32::NAN,
                });
            }
        }
        start = end;
    }
    return points;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "thinning_tests.rs"]
mod tests;
