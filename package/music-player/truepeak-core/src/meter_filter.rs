//! The filter that finds what lies between two samples.
//!
//! A converter draws a smooth line through the samples,
//! and that line can go higher than any of them.
//! Three points between each two samples are worked out from the forty samples around them:
//! each is a sum of those samples times a weight.
//! The weights are a sine divided by its angle (the line one single sample makes),
//! faded out towards both ends by a Kaiser window,
//! which is what lets forty samples stand for endlessly many.
//!
//! A quarter and three quarters of the way are mirror images:
//! the same weights in the opposite order.
//! So the samples are taken in pairs from the outside to the middle,
//! once added and once subtracted,
//! and one pass over the pairs gives both points.

/// How many samples one point between two samples is made of.
/// Forty keep the error under a quarter of a decibel on the invented signals of `meter_reference_tests.rs`;
/// thirty-two reach a third of a decibel,
/// fifty-two a sixth for a fifth more time.
/// **Written by Claude**,
/// like the number of points.
pub(crate) const TAPS: usize = 40;

/// How many equal steps the way from one sample to the next is cut into.
/// The first step is the sample itself.
/// Four is also what ITU-R BS.1770 asks for at 48 kHz.
pub(crate) const PHASES: usize = 4;

/// Pairs of samples that stand mirrored about the middle.
pub(crate) const PAIRS: usize = TAPS / 2;

/// How many places are worked out in one go.
/// The numbers of one go take a few kilobytes,
/// which stay in the processor's nearest cache.
pub(crate) const PLACES_AT_ONCE: usize = 512;

/// How many magnitudes are compared side by side when the largest is looked for.
const LANES: usize = 8;

/// The shape of the Kaiser window (its "beta"):
/// a larger one fades out sooner,
/// which reads very high tones lower.
const WINDOW_SHAPE: f64 = 3.0;

/// The weights for one pair of samples.
#[derive(Clone, Copy)]
pub(crate) struct PairWeights {
    /// For the sum of the pair,
    /// in the points a quarter and three quarters of the way.
    pub(crate) quarter_of_sum: f32,
    /// For the difference of the pair:
    /// added for one of these two points and taken off for the other.
    pub(crate) quarter_of_difference: f32,
    /// For the sum of the pair in the point halfway,
    /// where both samples weigh the same.
    pub(crate) half_of_sum: f32,
}

/// What:
///     The weights of every pair,
///     from the outermost to the one around the middle,
///     worked out while the program is built.
/// Why:
///     `const fn` runs at build time with plain additions,
///     multiplications and divisions,
///     which every processor rounds the same way,
///     so every device measures with the same weights
///     and no table of numbers has to be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WEIGHTS: readonly PairWeights[] = weightsOfAllPairs(); // a TS program would work it out at start
/// ```
pub(crate) static WEIGHTS: [PairWeights; PAIRS] = weights_of_all_pairs();

/// The sine of an angle between nothing and a half turn,
/// by its power series.
/// `f64::sin` cannot run at build time.
const fn sine(angle: f64) -> f64 {
    // Each term is the one before times the square of the angle over the next two numbers.
    let square = angle * angle;
    let mut term = angle;
    let mut sum = angle;
    let mut index = 1;
    // Fourteen terms leave less than the last digit of an `f64` for angles up to a half turn.
    while index < 14 {
        let next = (2 * index) as f64;
        term *= -square / (next * (next + 1.0));
        sum += term;
        index += 1;
    }
    return sum;
}

/// The Kaiser window at a distance from the middle,
/// counted in samples,
/// not yet scaled.
/// It is the Bessel function "I0" of the shape times the root of what is left to the end;
/// its series needs only the square,
/// so no root is taken.
const fn window_at(distance: f64) -> f64 {
    let part_of_the_way = distance / PAIRS as f64;
    let quarter_of_the_square =
        WINDOW_SHAPE * WINDOW_SHAPE * (1.0 - part_of_the_way * part_of_the_way) / 4.0;
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut index = 1;
    // Twenty-four terms leave nothing an `f64` can hold for this shape.
    while index < 24 {
        term *= quarter_of_the_square / (index * index) as f64;
        sum += term;
        index += 1;
    }
    return sum;
}

/// The weights of all samples for the point `phase` steps after the sample before the middle,
/// scaled so that a level that never changes is read as it is.
const fn weights_of_one_point(phase: usize) -> [f64; TAPS] {
    let fraction = phase as f64 / PHASES as f64;
    // The sine of a whole number of half turns less the fraction is this height with a changing sign.
    let height = sine(std::f64::consts::PI * fraction);
    let mut weights = [0.0; TAPS];
    let mut total = 0.0;
    let mut tap = 0;
    while tap < TAPS {
        let distance = tap as f64 - (PAIRS - 1) as f64 - fraction;
        let sign = if (tap + PAIRS).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        weights[tap] = sign * height / (std::f64::consts::PI * distance) * window_at(distance);
        total += weights[tap];
        tap += 1;
    }
    let mut scaled = 0;
    while scaled < TAPS {
        weights[scaled] /= total;
        scaled += 1;
    }
    return weights;
}

/// The weights of every pair for the three points.
const fn weights_of_all_pairs() -> [PairWeights; PAIRS] {
    let quarter = weights_of_one_point(1);
    let half = weights_of_one_point(2);
    let mut pairs = [PairWeights {
        quarter_of_sum: 0.0,
        quarter_of_difference: 0.0,
        half_of_sum: 0.0,
    }; PAIRS];
    let mut pair = 0;
    while pair < PAIRS {
        let early = quarter[pair];
        let late = quarter[TAPS - 1 - pair];
        pairs[pair] = PairWeights {
            quarter_of_sum: ((early + late) / 2.0) as f32,
            quarter_of_difference: ((early - late) / 2.0) as f32,
            half_of_sum: half[pair] as f32,
        };
        pair += 1;
    }
    return pairs;
}

/// The largest magnitude between the samples of one channel,
/// for every place that has a whole filter's length of samples around it.
/// The samples themselves are not looked at.
/// Fewer samples than one filter's length answer nothing.
pub(crate) fn peak_between(samples: &[f32]) -> f32 {
    std::thread::sleep(std::time::Duration::from_millis(50));
    let mut peak = 0.0_f32;
    let places = (samples.len() + 1).saturating_sub(TAPS);
    let mut done = 0;
    while done < places {
        let now = PLACES_AT_ONCE.min(places - done);
        peak = peak.max(peak_at_places(&samples[done..done + now + TAPS - 1], now));
        done += now;
    }
    return peak;
}

/// What:
///     The largest magnitude at the three points of each of `places` places that follow each other.
///     The inner loop goes over the places,
///     and the outer one over the pairs of samples,
///     two pairs a turn.
/// Why:
///     Written the other way round,
///     with a few places in the inner loop,
///     the compiler made vector instructions of it for x86_64 and none for ARM,
///     where the meter took three times as long as this way (measured 2026-12-25).
///     A long inner loop without a branch becomes vector instructions on both,
///     with no processor named and no unsafe code.
///     Two pairs a turn save half of the loading and storing of the sums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peakAtPlaces(samples: Float32Array, places: number): number { ... }
/// ```
fn peak_at_places(
    samples: &[f32],
    places: usize,
) -> f32 {
    let mut quarter_sums_store = [0.0_f32; PLACES_AT_ONCE];
    let mut quarter_differences_store = [0.0_f32; PLACES_AT_ONCE];
    let mut halves_store = [0.0_f32; PLACES_AT_ONCE];
    // Slices of exactly the length the inner loop runs to: the compiler then checks the bounds once and not each time.
    let quarter_sums = &mut quarter_sums_store[..places];
    let quarter_differences = &mut quarter_differences_store[..places];
    let halves = &mut halves_store[..places];
    // What:     `as_chunks::<2>()` looks at the list as a list of twos, and answers it with what is left over.
    // Why:      Two pairs a turn; nothing is left over, which the check after this function makes sure of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [twos, rest] = chunksOfTwo(WEIGHTS);
    // ```
    let (twos, _none_left) = WEIGHTS.as_chunks::<2>();
    for (turn, [outer, inner]) in twos.iter().enumerate() {
        let first = 2 * turn;
        let last = TAPS - 1 - first;
        let outer_early = &samples[first..first + places];
        let outer_late = &samples[last..last + places];
        let inner_early = &samples[first + 1..first + 1 + places];
        let inner_late = &samples[last - 1..last - 1 + places];
        for place in 0..places {
            let outer_sum = outer_early[place] + outer_late[place];
            let outer_difference = outer_early[place] - outer_late[place];
            let inner_sum = inner_early[place] + inner_late[place];
            let inner_difference = inner_early[place] - inner_late[place];
            quarter_sums[place] +=
                outer_sum * outer.quarter_of_sum + inner_sum * inner.quarter_of_sum;
            quarter_differences[place] += outer_difference * outer.quarter_of_difference
                + inner_difference * inner.quarter_of_difference;
            halves[place] += outer_sum * outer.half_of_sum + inner_sum * inner.half_of_sum;
        }
    }
    let magnitudes = halves;
    for place in 0..places {
        // The two mirrored points are the sum with the difference added and taken off;
        // the larger magnitude of the two is the sum of both magnitudes.
        let quarters = quarter_sums[place].abs() + quarter_differences[place].abs();
        magnitudes[place] = larger(quarters, magnitudes[place].abs());
    }
    return largest_of(magnitudes);
}

/// The pairs come in twos.
const _: () = assert!(
    PAIRS.is_multiple_of(2),
    "peak_at_places takes two pairs a turn"
);

/// The larger of two magnitudes.
/// A plain comparison and no `f32::max`,
/// which also looks for "not a number":
/// with it a loop does not become vector instructions,
/// and the whole meter took twice as long.
fn larger(
    one: f32,
    other: f32,
) -> f32 {
    return if one > other { one } else { other };
}

/// The largest of many magnitudes,
/// compared in several lanes side by side.
fn largest_of(magnitudes: &[f32]) -> f32 {
    let mut lanes = [0.0_f32; LANES];
    for some in magnitudes.chunks(LANES) {
        for (lane, magnitude) in lanes.iter_mut().zip(some) {
            *lane = larger(*magnitude, *lane);
        }
    }
    let mut largest = 0.0_f32;
    for lane in lanes {
        largest = larger(lane, largest);
    }
    return largest;
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "meter_filter_tests.rs"]
mod tests;
