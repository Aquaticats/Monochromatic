//! What:
//!     The controls of `thinning.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('momentsWorthAPoint', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './thinning.ts';
/// ```
use super::*;

/// The moments that got a point.
fn moments_of(points: &[Point]) -> Vec<u64> {
    return points.iter().map(|point| return point.moment).collect();
}

/// The points of `from..to` for a function that knows the value of each moment.
fn points_of(
    from: u64,
    to: u64,
    group: u64,
    value_at: impl Fn(u64) -> f32,
) -> Vec<Point> {
    let values: Vec<f32> = (from..to).map(value_at).collect();
    return moments_worth_a_point(from, group, &values);
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_wide_graph_gives_every_moment_a_point() {
    assert_eq!(moments_in_a_group(300, 600.0), 1);
    let points: Vec<Point> = points_of(3, 6, 1, |moment| return moment as f32);
    assert_eq!(moments_of(&points), [3, 4, 5]);
}

#[test]
fn a_narrow_graph_gets_no_more_than_one_point_for_two_dots() {
    // `for (a, b) in [...]` runs the block for each pair.
    for (span, width) in [(300, 246.0), (300, 100.0), (86_400, 1_900.0), (10, 0.0)] {
        let group: u64 = moments_in_a_group(span, width);
        let points: Vec<Point> = points_of(0, span, group, |moment| {
            // Values that jump up and down, so that each group has two points.
            return (moment * 7 % 11) as f32;
        });
        let most: usize = (width / DOTS_FOR_A_POINT).max(1.0) as usize + 1;
        assert!(points.len() <= most, "{span} {width}: {}", points.len());
    }
}

#[test]
fn a_group_keeps_its_lowest_and_its_highest_in_the_order_of_time() {
    let values: [f32; 8] = [5.0, 9.0, 1.0, 5.0, 2.0, 2.0, 2.0, 2.0];
    let points: Vec<Point> = points_of(0, 8, 4, |moment| return values[moment as usize]);
    // The second group has one value, and one point is enough for it.
    assert_eq!(moments_of(&points), [1, 2, 4]);
}

#[test]
fn a_peak_keeps_its_point_while_the_graph_moves_on() {
    let peak_at = |from: u64| -> bool {
        return points_of(from, from + 100, 7, |moment| {
            return if moment == 60 {
                100.0
            } else {
                (moment % 5) as f32
            };
        })
        .iter()
        .any(|point| return point.moment == 60);
    };
    // `(0..60)` counts from 0 to 59.
    assert!((0..60).all(peak_at));
}

#[test]
fn a_group_without_a_reading_is_a_gap() {
    let points: Vec<Point> = points_of(0, 6, 2, |moment| {
        return if (2..4).contains(&moment) {
            f32::NAN
        } else {
            1.0
        };
    });
    assert_eq!(moments_of(&points), [0, 2, 4]);
    assert!(points[1].value.is_nan());
}

#[test]
fn no_time_gives_no_points() {
    assert_eq!(points_of(5, 5, 3, |_| return 1.0), []);
}
