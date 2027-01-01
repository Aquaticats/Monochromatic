//! The filter's weights against the design worked out another way,
//! and its time against the same filter written the plain way.

/// What:
///     The filter and its weights,
///     from the file these tests belong to.
/// Why:
///     The weights are checked one by one,
///     and the largest magnitude is what is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PAIRS, PHASES, TAPS, WEIGHTS, WINDOW_SHAPE, peakBetween } from './meter-filter';
/// ```
use super::{
    PAIRS,
    PHASES,
    TAPS,
    WEIGHTS,
    WINDOW_SHAPE,
    peak_between,
};
/// What:
///     `black_box(value)` hands the value back and tells the compiler that somebody looks at it.
/// Why:
///     A peak nobody reads would not be worked out at all,
///     and nothing would be timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
use std::hint::black_box;
/// What:
///     `Duration` is a length of time and `Instant` a point on a clock that never goes back.
/// Why:
///     Two ways of doing the same work are timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now()
/// ```
use std::time::{
    Duration,
    Instant,
};

use monochromatic_waiting_in_tests::hold_to_the_limit;

/// The weight of one sample for a point,
/// before scaling,
/// with the sine and the root of the standard library.
fn weight_by_the_library(
    tap: usize,
    phase: usize,
) -> f64 {
    let distance = tap as f64 - (PAIRS - 1) as f64 - phase as f64 / PHASES as f64;
    let angle = std::f64::consts::PI * distance;
    let part_of_the_way = distance / PAIRS as f64;
    return angle.sin() / angle
        * bessel_i0(WINDOW_SHAPE * (1.0 - part_of_the_way * part_of_the_way).sqrt());
}

/// The Bessel function the Kaiser window is made of,
/// summed until a term adds nothing.
fn bessel_i0(argument: f64) -> f64 {
    let mut sum = 0.0;
    let mut term = 1.0_f64;
    let mut index = 0.0;
    while sum + term * term != sum {
        sum += term * term;
        index += 1.0;
        term *= argument / 2.0 / index;
    }
    return sum;
}

/// All weights of one point,
/// scaled to a sum of one.
fn weights_by_the_library(phase: usize) -> Vec<f64> {
    let mut weights = Vec::with_capacity(TAPS);
    for tap in 0..TAPS {
        weights.push(weight_by_the_library(tap, phase));
    }
    let total: f64 = weights.iter().sum();
    for weight in &mut weights {
        *weight /= total;
    }
    return weights;
}

// The weights worked out while building are the design's, to the last place an `f32` holds.
#[test]
fn the_weights_are_a_sine_over_its_angle_faded_by_a_kaiser_window() {
    let quarter = weights_by_the_library(1);
    let half = weights_by_the_library(2);
    for (pair, weights) in WEIGHTS.iter().enumerate() {
        let early = f64::from(weights.quarter_of_sum) + f64::from(weights.quarter_of_difference);
        let late = f64::from(weights.quarter_of_sum) - f64::from(weights.quarter_of_difference);
        let mirror = TAPS - 1 - pair;
        let allowed = f64::from(f32::EPSILON);
        assert!(
            (early - quarter[pair]).abs() < allowed,
            "pair {pair}: {early} is not {}",
            quarter[pair]
        );
        assert!(
            (late - quarter[mirror]).abs() < allowed,
            "pair {pair}: {late} is not {}",
            quarter[mirror]
        );
        assert!(
            (f64::from(weights.half_of_sum) - half[pair]).abs() < allowed,
            "pair {pair}, halfway"
        );
    }
}

/// The same filter written the plain way:
/// every point of every place is a sum over all its samples.
fn peak_the_plain_way(
    samples: &[f32],
    points: &[Vec<f32>],
) -> f32 {
    let mut peak = 0.0_f32;
    for place in samples.windows(TAPS) {
        for weights in points {
            let mut sum = 0.0_f32;
            for (sample, weight) in place.iter().zip(weights) {
                sum += sample * weight;
            }
            peak = peak.max(sum.abs());
        }
    }
    return peak;
}

// The background measures whole libraries through this filter. Working on many places at once must stay worth its
// longer code: it is timed in turns with the plain way on the same samples, and the best turn of each counts, so that
// whatever else the computer does in between does not.
#[test]
fn many_places_at_once_are_faster_than_the_plain_way_and_read_the_same() {
    let mut samples = Vec::new();
    for index in 0..TAPS * 1_000 {
        samples.push((index as f32 * 0.7).sin() * (index as f32 * 0.013).cos());
    }
    let mut points = Vec::new();
    for phase in 1..PHASES {
        let mut weights = Vec::new();
        for weight in weights_by_the_library(phase) {
            weights.push(weight as f32);
        }
        points.push(weights);
    }
    let mut best_at_once = Duration::MAX;
    let mut best_plain = Duration::MAX;
    for _turn in 0..5 {
        let at_once_start = Instant::now();
        let at_once = peak_between(black_box(&samples));
        best_at_once = best_at_once.min(at_once_start.elapsed());
        let plain_start = Instant::now();
        let plain = peak_the_plain_way(black_box(&samples), &points);
        best_plain = best_plain.min(plain_start.elapsed());
        assert!((at_once - plain).abs() < 1e-5, "{at_once} is not {plain}");
    }
    println!("at once {best_at_once:?}, the plain way {best_plain:?}");
    // Measured on 2026-12-25: a fifth of the plain way's time without much optimization, a tenth with it.
    hold_to_the_limit(
        best_at_once,
        best_plain / 2,
        "the filter on many places at once against the plain way",
    );
}
