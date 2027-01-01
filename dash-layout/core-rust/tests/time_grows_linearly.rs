//! What:
//!     Times the layout at two sizes of its input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the time of a dashed line', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// The line under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DashedLine, type Pattern, type Place } from '@monochromatic-dev/dash-layout';
/// ```
use monochromatic_dash_layout::{
    DashedLine,
    Pattern,
    Place,
};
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

/// A line of dashes.
const DASHES: Pattern = Pattern {
    ink: 6.0,
    gap: 3.0,
    dot: None,
};

/// So many points,
/// either level or going up and down with each one.
fn points(
    count: usize,
    is_level: bool,
) -> Vec<Place> {
    return (0..count)
        .map(|number| {
            return Place {
                x: number as f64,
                y: if is_level || number % 2 == 0 {
                    10.0
                } else {
                    40.0
                },
            };
        })
        .collect();
}

/// A line that never turns has only one stretch to lay out,
/// and one that always turns has one for each point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('laying out grows with the number of points', () => ...);
/// ```
#[test]
fn laying_out_grows_with_the_number_of_points() {
    for (name, is_level) in [("a level line", true), ("a line of peaks", false)] {
        assert_time_grows_linearly(
            name,
            1_000,
            |count: usize| return points(count, is_level),
            |places: &mut Vec<Place>| {
                let mut line: DashedLine = DashedLine::new(DASHES);
                for place in places.iter() {
                    line.push(*place);
                }
                std::hint::black_box(&line);
            },
        );
    }
}
