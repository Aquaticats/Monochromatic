//! What:
//!     The values a graph shows at a moment,
//!     and the number at the top of its scale.
//! Why:
//!     Drawing,
//!     the texts and the limit line all ask for them,
//!     and have to get the same answer.
//!     The controls are in `drawing_tests.rs`,
//!     which compares the answers with what is drawn.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const valueAt = ({ shown, history, line, moment }: Args): number => ...;
//! export const topOfTheScale = ({ shown, history, span }: Args): number => ...;
//! ```

/// The past readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type History } from './history.ts';
/// ```
use crate::history::History;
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
/// import { type Point } from './thinning.ts';
/// ```
use crate::thinning::Point;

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
///     The first moment of the drawing.
///     The newest one is at the right edge and the span ends at the left one,
///     also while the program has not run that long.
pub fn first_moment(
    history: &History,
    span: u32,
) -> u64 {
    return history.moments().saturating_sub(u64::from(span) + 1);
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
pub fn highest<'a>(points: impl IntoIterator<Item = &'a Point>) -> f64 {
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
pub fn top_for(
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
